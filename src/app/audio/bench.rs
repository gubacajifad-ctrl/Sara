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
    Foundation::{HANDLE, WAIT_TIMEOUT},
    System::{ProcessStatus::*, Threading::*},
};

static REFERENCE: AtomicBool = AtomicBool::new(false);
pub(super) fn reference() -> bool {
    REFERENCE.load(Ordering::Relaxed)
}
static MEASURING: AtomicBool = AtomicBool::new(false);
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
        "audio,versao,segundos,total_bytes,sara_bytes,whisper_bytes,commit_bytes,texto"
    )
    .unwrap();
    thread::sleep(Duration::from_millis(1500));
    let mut wav = hound::WavReader::open(format!("benchmarks/{path}.wav")).unwrap();
    let rate = wav.spec().sample_rate;
    let data: Vec<_> = wav.samples::<i16>().map(Result::unwrap).collect();
    let mut previous = None;
    for old in [i % 2 == 0, i % 2 != 0] {
        REFERENCE.store(old, Ordering::Relaxed);
        let voice = Voice::default();
        let samples = (data.clone(), rate);
        let start = Instant::now();
        let text = transcribe(samples, &voice).unwrap();
        let seconds = start.elapsed().as_secs_f64();
        let [total, ui, asr, commit] = *PEAKS.lock().unwrap();
        assert!(asr > 0);
        writeln!(
            file,
            "{path},{},{seconds:.3},{total},{ui},{asr},{commit},\"{}\"",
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
