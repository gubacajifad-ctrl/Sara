//! Test-only executable mode. No microphone or provider is used.
use super::*;
use std::{
    fs::File,
    os::windows::io::{AsHandle, AsRawHandle},
    process::Child,
    thread,
    time::Duration,
};
use windows_sys::Win32::{
    Foundation::{FILETIME, HANDLE, WAIT_TIMEOUT},
    System::{ProcessStatus::*, Threading::*},
};

static REFERENCE: AtomicBool = AtomicBool::new(false);
pub(super) fn reference() -> bool {
    REFERENCE.load(Ordering::Relaxed)
}
static MEASURING: AtomicBool = AtomicBool::new(false);

static CPU: Mutex<f64> = Mutex::new(0.);
fn cpu(handle: HANDLE) -> f64 {
    let mut times = [FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    }; 4];
    // SAFETY: the process handle is valid until the observer exits.
    unsafe {
        let [a, b, k, u] = &mut times;
        assert_ne!(GetProcessTimes(handle, a, b, k, u), 0);
    }
    times[2..]
        .iter()
        .map(|t| (u64::from(t.dwHighDateTime) << 32) + u64::from(t.dwLowDateTime))
        .sum::<u64>() as f64
        / 1e7
}
static PEAKS: Mutex<[usize; 4]> = Mutex::new([0; 4]);

fn counters(handle: HANDLE) -> PROCESS_MEMORY_COUNTERS {
    // SAFETY: plain numeric fields, initialized to zero, with the exact buffer length.
    unsafe {
        let mut data: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
        let size = size_of_val(&data) as u32;
        assert_ne!(K32GetProcessMemoryInfo(handle, &mut data, size), 0);
        data
    }
}

pub(super) fn observe(child: &Child) -> Option<thread::JoinHandle<()>> {
    if !MEASURING.load(Ordering::Relaxed) {
        return None;
    }
    let handle = child.as_handle().try_clone_to_owned().unwrap();
    Some(thread::spawn(move || {
        let mut peaks = [0; 4];
        loop {
            // SAFETY: this thread owns the duplicate handle until the last sample.
            let ui = counters(unsafe { GetCurrentProcess() });
            let asr = counters(handle.as_raw_handle());
            for (max, value) in peaks.iter_mut().zip([
                ui.WorkingSetSize + asr.WorkingSetSize,
                ui.WorkingSetSize,
                asr.PeakWorkingSetSize,
                ui.PagefileUsage + asr.PagefileUsage,
            ]) {
                *max = (*max).max(value);
            }
            // SAFETY: the process handle remains valid even if the child exits.
            if unsafe { WaitForSingleObject(handle.as_raw_handle(), 5) } != WAIT_TIMEOUT {
                break;
            }
        }
        *CPU.lock().unwrap() = cpu(handle.as_raw_handle());
        *PEAKS.lock().unwrap() = peaks;
    }))
}

pub(crate) fn running() -> bool {
    MEASURING.load(Ordering::Relaxed)
}
pub(crate) fn benchmark() {
    MEASURING.store(true, Ordering::Relaxed);
    thread::spawn(|| {
        let result = std::panic::catch_unwind(run);
        std::process::exit(i32::from(result.is_err()));
    });
}
fn run() {
    let i = std::env::args().nth(2).unwrap().parse::<usize>().unwrap();
    let path = ["fala", "amostra1", "amostra2", "amostra3"][i];
    let mut file = File::create(format!("target/voz-{i}.csv")).unwrap();
    writeln!(
        file,
        "audio,versao,segundos,total_bytes,sara_bytes,whisper_bytes,commit_bytes,cpu_s,ativa_bytes,texto"
    )
    .unwrap();
    thread::sleep(Duration::from_millis(1500));
    let current = unsafe { GetCurrentProcess() };
    let active = counters(current).WorkingSetSize;
    let mut wav = hound::WavReader::open(format!("benchmarks/{path}.wav")).unwrap();
    let rate = wav.spec().sample_rate;
    let data: Vec<_> = wav.samples::<i16>().map(Result::unwrap).collect();
    let mut previous = None;
    let first_old = (i % 2 == 0) != std::env::args().any(|arg| arg == "--reverse");
    for old in [first_old, !first_old] {
        REFERENCE.store(old, Ordering::Relaxed);
        let voice = Voice::default();
        let samples = (data.clone(), rate);
        let initial = cpu(current);
        let start = Instant::now();
        let text = transcribe(samples, &voice).unwrap();
        let seconds = start.elapsed().as_secs_f64();
        let consumed = *CPU.lock().unwrap() + cpu(current) - initial;
        let [total, ui, asr, commit] = *PEAKS.lock().unwrap();
        assert!(asr > 0);
        writeln!(
            file,
            "{path},{},{seconds:.3},{total},{ui},{asr},{commit},{consumed:.3},{active},\"{}\"",
            if old { "anterior" } else { "nova" },
            text.replace('"', "\"\"")
        )
        .unwrap();
        if let Some(before) = previous {
            assert_eq!(text, before);
        }
        previous = Some(text);
    }
}
