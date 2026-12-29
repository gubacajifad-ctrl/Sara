#[cfg(feature = "bench-voice")]
pub(crate) mod bench;
mod budget;
use crate::app::data::{Quality, Voice};
use anyhow::{Context, Result, bail, ensure};
pub const LANGUAGES: [(&str, &str); 4] = [
    ("Português", "pt"),
    ("Automático", "auto"),
    ("Inglês", "en"),
    ("Espanhol", "es"),
];

pub fn devices() -> Result<Vec<String>> {
    Ok(cpal::default_host()
        .input_devices()?
        .filter_map(|d| d.name().ok())
        .collect())
}
use cpal::{
    FromSample, SampleFormat, SizedSample,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::{
    io::{Cursor, Write},
    os::windows::process::CommandExt,
    process::{Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};
pub const SILENCE: &str = "Não consegui ouvir. Tente de novo.";
pub struct Mic {
    stream: cpal::Stream,
    samples: Arc<Mutex<Vec<i16>>>,
    rate: u32,
    failed: Arc<AtomicBool>,
    pub start: Instant,
}
impl Mic {
    pub fn open(device: Option<&str>) -> Result<Self> {
        let host = cpal::default_host();
        let d = match device {
            None => host.default_input_device(),
            Some(name) => host
                .input_devices()?
                .find(|d| d.name().ok().as_deref() == Some(name)),
        }
        .context("Microfone indisponível. Confira a aba Voz.")?;
        let cfg = d
            .default_input_config()
            .context("Verifique a permissão do microfone.")?;
        let rate = cfg.sample_rate().0;
        let samples = Arc::new(Mutex::new(Vec::with_capacity(16000 * 3)));
        let failed = Arc::new(AtomicBool::new(false));
        let stream = match cfg.sample_format() {
            SampleFormat::F32 => capture::<f32>,
            SampleFormat::I16 => capture::<i16>,
            SampleFormat::U16 => capture::<u16>,
            SampleFormat::I32 => capture::<i32>,
            _ => bail!("Formato de microfone incompatível."),
        }(&d, &cfg.config(), samples.clone(), failed.clone())?;
        stream.play()?;
        Ok(Self {
            stream,
            samples,
            rate: rate.min(16000),
            failed,
            start: Instant::now(),
        })
    }
    pub fn failed(&self) -> bool {
        self.failed.load(Ordering::Relaxed)
    }
    pub fn finished_speaking(&self, sensitivity: usize) -> bool {
        self.samples
            .try_lock()
            .is_ok_and(|data| speech_ended(&data, self.rate as usize, sensitivity))
    }
    pub fn finish(self) -> Result<(Vec<i16>, u32)> {
        drop(self.stream);
        ensure!(
            !self.failed.load(Ordering::Relaxed),
            "Microfone desconectado."
        );
        let data = std::mem::take(
            &mut *self
                .samples
                .lock()
                .map_err(|_| anyhow::anyhow!("Erro de gravação."))?,
        );
        Ok((data, self.rate))
    }
}
fn capture<T: SizedSample>(
    d: &cpal::Device,
    cfg: &cpal::StreamConfig,
    samples: Arc<Mutex<Vec<i16>>>,
    failed: Arc<AtomicBool>,
) -> Result<cpal::Stream>
where
    f32: FromSample<T>,
{
    let channels = cfg.channels as usize;
    // Downmix and average into 16 kHz frames as samples arrive. Carry the
    // fractional position across callbacks, including for 44.1 kHz devices.
    let source = cfg.sample_rate.0;
    let target = source.min(16000);
    let limit = target as usize * 120;
    let (mut phase, mut sum, mut count) = (0, 0.0, 0u32);
    Ok(d.build_input_stream(
        cfg,
        move |block: &[T], _| {
            if let Ok(mut data) = samples.lock() {
                for frame in block.chunks_exact(channels) {
                    if data.len() >= limit {
                        break;
                    }
                    sum += frame.iter().map(|v| v.to_sample::<f32>()).sum::<f32>();
                    count += channels as u32;
                    phase += target;
                    if phase >= source {
                        data.push((sum * (32768. / count as f32)) as i16);
                        phase -= source;
                        sum = 0.;
                        count = 0;
                    }
                }
            }
        },
        move |_| failed.store(true, Ordering::Relaxed),
        None,
    )?)
}
fn audible(samples: &[i16], sensitivity: usize) -> bool {
    let threshold = [0.000012, 0.000002, 0.00008][sensitivity.min(2)];
    samples.iter().map(|v| f32::from(*v).powi(2)).sum::<f32>()
        > threshold * 32768_f32.powi(2) * samples.len() as f32
}

fn speech_ended(data: &[i16], rate: usize, sensitivity: usize) -> bool {
    let pause = rate * 3 / 2;
    if data.len() < pause {
        return false;
    }
    let (speech, tail) = data.split_at(data.len() - pause);
    let frame = rate / 50;
    !tail.chunks_exact(frame).any(|x| audible(x, sensitivity))
        && speech
            .rchunks_exact(frame)
            .take(250)
            .filter(|x| audible(x, sensitivity))
            .nth(11)
            .is_some()
}

#[test]
fn wait_for_speech_then_pause() {
    let mut samples = vec![0; 32000];
    assert!(!speech_ended(&samples, 16000, 0));
    samples.extend(vec![900; 16000]);
    assert!(!speech_ended(&samples, 16000, 0));
    samples.extend(vec![0; 24000]);
    assert!(speech_ended(&samples, 16000, 0));
}

fn wav(data: &[i16], rate: u32, sensitivity: usize) -> Result<Vec<u8>> {
    let step = rate as usize;
    let frame = step / 50;
    let mut voiced = data
        .chunks(frame)
        .enumerate()
        .filter(|(_, x)| audible(x, sensitivity))
        .map(|(i, _)| i);
    let first = voiced.next().context(SILENCE)?;
    let mut last = voiced.nth(4).context(SILENCE)?;
    if let Some(end) = voiced.next_back() {
        last = end
    }
    ensure!(data.len() > step / 4, SILENCE);
    let data = &data[first.saturating_sub(12) * frame..((last + 16) * frame).min(data.len())];
    let peak = data.iter().fold(0f32, |a, x| a.max(f32::from(*x).abs()));
    let gain = ((0.85 * 32767.) / peak).clamp(1., 6.);
    let mut bytes = Cursor::new(Vec::with_capacity(
        44 + 2 * (data.len() * 16000 / step).max(17600),
    ));
    let mut w = hound::WavWriter::new(
        &mut bytes,
        hound::WavSpec {
            channels: 1,
            sample_rate: 16000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        },
    )?;
    let len = data.len() * 16000 / step;
    if step == 16000 {
        for &v in data {
            w.write_sample((f32::from(v) * gain) as i16)?;
        }
        for _ in len..17600 {
            w.write_sample(0_i16)?;
        }
    } else {
        for i in 0..len.max(17600) {
            let a = i * step / 16000;
            let b = ((i + 1) * step / 16000).max(a + 1).min(data.len());
            let v = if a < b {
                data[a..b].iter().map(|&x| f32::from(x)).sum::<f32>() / (b - a) as f32
            } else {
                0.
            };
            w.write_sample((v * gain) as i16)?;
        }
    }
    w.finalize()?;
    Ok(bytes.into_inner())
}
pub fn transcribe((data, rate): (Vec<i16>, u32), voice: &Voice) -> Result<String> {
    let bytes = wav(&data, rate, voice.sensitivity)?;
    drop(data);
    let model = match voice.quality {
        Quality::Quick => "modelos/tiny-q5.bin",
        Quality::Balanced => "modelos/base-q8.bin",
        Quality::Precise => "modelos/base.bin",
    };
    let lang = LANGUAGES[voice.language.min(LANGUAGES.len() - 1)].1;
    let dir = crate::voice_dir()?;
    for file in [model, "sara-voz.exe"] {
        ensure!(
            dir.join(file).is_file(),
            "Falta {file} na pasta voz da Sara."
        );
    }
    #[cfg(feature = "bench-voice")]
    let reference = bench::reference();

    let engine = dir.join("sara-voz.exe");
    #[cfg(feature = "bench-voice")]
    let engine = if reference {
        dir.parent().unwrap().join("target/release040/sara-voz.exe")
    } else {
        engine
    };
    let mut command = Command::new(engine);
    // One transcription at a time. Restore the UI's original policy on all exits.
    let budget = (!voice.unlimited_ram)
        .then(budget::Budget::begin)
        .transpose()?;
    // A vocabulary hint helps short PT-BR dictation. Long clips have their
    // own context and can echo a prompt when using the reduced encoder window.
    let short_pt = lang == "pt" && voice.quality != Quality::Quick && bytes.len() <= 44 + 7 * 32000;
    if short_pt {
        command.args(["--prompt","Português do Brasil. Sara, crie uma tarefa. Agende um lembrete para amanhã. Anote, por favor. Agenda, horários, minutos e compromissos."]);
    }
    if voice.quality != Quality::Precise {
        // 50 encoder positions per second, with headroom around speech.
        let frames = bytes.len().div_ceil(640) + 160;
        let context = if voice.quality == Quality::Balanced && frames <= 576 {
            // Keep at least 3.2 seconds of padding. A shorter window can drop words.
            576
        } else if frames <= 640 {
            640
        } else if frames <= 1024 {
            1024
        } else {
            0
        };
        let threads = std::thread::available_parallelism().map_or(3, |n| n.get().clamp(1, 3));
        command.args([
            "-fa",
            "-bo",
            "1",
            "-bs",
            if short_pt { "2" } else { "1" },
            "-nf",
            "-ac",
            &context.to_string(),
            "-t",
            &threads.to_string(),
        ]);
    }
    let mut child = command
        .current_dir(dir)
        .creation_flags(0x08000000)
        // Keep stdin for the WAV. A named output prefix lets the Windows CLI
        // print segments to stdout without trying to open /dev/stdout.
        .args([
            "-m", model, "-l", lang, "-nt", "-np", "-sns", "-of", "sara", "-f", "-",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .context("Falha ao abrir o Whisper.")?;
    if let Some(limit) = &budget
        && let Err(e) = limit.apply(&child)
    {
        let _ = child.kill();
        let _ = child.wait();
        return Err(e);
    }
    #[cfg(feature = "bench-voice")]
    let observer = bench::observe(&child);
    let written = child
        .stdin
        .take()
        .context("Falha de áudio.")?
        .write_all(&bytes);
    drop(bytes);
    let out = child.wait_with_output()?;
    #[cfg(feature = "bench-voice")]
    if let Some(observer) = observer {
        observer.join().expect("Monitor");
    }
    written?;
    ensure!(out.status.success(), "Falha no Whisper local.");
    let text = clean_transcript(&String::from_utf8_lossy(&out.stdout));
    ensure!(
        text.chars().any(char::is_alphabetic) && !text.starts_with(['[', '(']),
        SILENCE
    );
    Ok(text)
}
// Collapse only full-utterance loops. Preserve deliberate word repetitions.
fn clean_transcript(s: &str) -> String {
    let words: Vec<_> = s.split_whitespace().collect();
    if words.len() >= 18 {
        let normalized: Vec<_> = words
            .iter()
            .map(|w| {
                w.trim_matches(|c: char| !c.is_alphanumeric())
                    .to_lowercase()
            })
            .collect();
        for n in 6..=words.len() / 3 {
            if words.len().is_multiple_of(n) && normalized.chunks(n).all(|v| v == &normalized[..n])
            {
                return words[..n].join(" ");
            }
        }
    }
    words.join(" ")
}
#[cfg(test)]
mod tests {
    #[test]
    fn repeated_segments() {
        let phrase = "Oi, Sara! Lembre de pegar os documentos.";
        assert_eq!(
            clean_transcript(&format!("{phrase} {phrase} {phrase}")),
            phrase
        );
        assert_eq!(clean_transcript("sim, sim, sim"), "sim, sim, sim");
    }
    #[test]
    #[ignore = "transcreve amostras com o motor local"]
    fn portuguese_clips() {
        for (file, expected) in [
            ("amostra1", "pasta"),
            ("amostra2", "memória"),
            ("amostra3", "reunião"),
            ("fala", "dia"),
        ] {
            let mut r = hound::WavReader::open(format!("benchmarks/{file}.wav")).unwrap();
            let rate = r.spec().sample_rate;
            let samples = r.samples::<i16>().collect::<Result<Vec<_>, _>>().unwrap();
            let t = transcribe((samples, rate), &Voice::default()).unwrap();
            println!("{file}: {t}");
            assert!(t.to_lowercase().contains(expected));
        }
    }

    use super::*;
    #[test]
    fn silence() {
        assert!(wav(&vec![0_i16; 48000], 48000, 0).is_err())
    }
    #[test]
    fn trim_and_gain() {
        let mut samples = vec![0_i16; 16000 * 5];
        samples[32000..48000].fill(65);
        assert!(wav(&samples, 16000, 0).is_err());
        let r = hound::WavReader::new(Cursor::new(wav(&samples, 16000, 1).unwrap())).unwrap();
        assert!(r.duration() < 32000);
        assert!(r.into_samples::<i16>().any(|v| v.unwrap() > 300));
    }
    #[test]
    fn converts() {
        let bytes = wav(&vec![6500; 96000], 48000, 0).unwrap();
        let r = hound::WavReader::new(Cursor::new(bytes)).unwrap();
        assert_eq!(r.duration(), 32000)
    }
    #[test]
    #[ignore = "abre o microfone padrão por meio segundo e descarta as amostras"]
    fn microphone() {
        let mic = Mic::open(None).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(500));
        let (samples, rate) = mic.finish().unwrap();
        println!("{} amostras a {rate} Hz", samples.len());
        assert!(samples.len() > rate as usize / 10);
    }
    #[test]
    #[ignore = "usa fala sintética de teste e o modelo local"]
    fn voice() {
        let mut r = hound::WavReader::open("benchmarks/fala.wav").unwrap();
        let rate = r.spec().sample_rate;
        let data: Vec<_> = r.samples::<i16>().map(|v| v.unwrap()).collect();
        for quality in [Quality::Quick, Quality::Balanced, Quality::Precise] {
            let t = transcribe(
                (data.clone(), rate),
                &Voice {
                    quality,
                    ..Voice::default()
                },
            )
            .unwrap();
            println!("{t}");
            assert!(t.contains("dia"));
            crate::app::data::http_tests::exercise(t);
        }
    }
}
