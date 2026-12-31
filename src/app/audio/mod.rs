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
    io::Write,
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
// Mean square level in 20 ms frames. Estimate the background from the
// quieter frames, so a steady fan does not keep a recording alive.
fn power(samples: &[i16]) -> f32 {
    samples.iter().map(|&x| f32::from(x).powi(2)).sum::<f32>() / samples.len() as f32
}
fn gate(levels: &[f32], sensitivity: usize) -> f32 {
    let base = [0.000012, 0.000002, 0.00008][sensitivity.min(2)] * 32768_f32.powi(2);
    if levels.len() < 12 {
        return base;
    }
    let mut scratch = [0f32; 325];
    let mut extra;
    let sorted = if levels.len() <= scratch.len() {
        let dst = &mut scratch[..levels.len()];
        dst.copy_from_slice(levels);
        dst
    } else {
        extra = levels.to_vec();
        &mut extra[..]
    };
    let i = sorted.len() / 10;
    let floor = *sorted.select_nth_unstable_by(i, f32::total_cmp).1;
    let j = sorted.len() - 1 - i;
    let high = *sorted.select_nth_unstable_by(j, f32::total_cmp).1;
    // Keep the user's manual low-sensitivity setting. Recover weak speech
    // only when levels vary and have a clear margin over the noise floor.
    let varied = levels.iter().any(|&p| p > high * 1.05);
    let threshold = if sensitivity < 2 && varied && high < base * 4. && high > floor * 5. {
        let minimum = if sensitivity == 1 { 8. } else { 16. };
        (high * 0.1).clamp(minimum * minimum, base)
    } else {
        base
    };
    threshold.max(floor * 1.65)
}
fn speech_ended(data: &[i16], rate: usize, sensitivity: usize) -> bool {
    let frame = rate / 50;
    if frame == 0 || data.len() < frame * 87 {
        return false;
    }
    let recent = &data[data.len().saturating_sub(frame * 325)..];
    let mut buffer = [0f32; 325];
    let levels = &mut buffer[..recent.len() / frame];
    for (slot, chunk) in levels.iter_mut().zip(recent.rchunks_exact(frame)) {
        *slot = power(chunk);
    }
    let threshold = gate(levels, sensitivity);
    levels[..75].iter().all(|&p| p <= threshold)
        && levels[75..]
            .iter()
            .filter(|&&p| p > threshold)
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

struct Prepared<'a> {
    samples: &'a [i16],
    rate: usize,
    gain: f32,
    len: usize,
}
impl<'a> Prepared<'a> {
    fn new(input: &'a [i16], rate: u32, sensitivity: usize) -> Result<Self> {
        let rate = rate as usize;
        ensure!((1000..=384000).contains(&rate), "Taxa de áudio inválida.");
        ensure!(input.len() > rate / 4, SILENCE);
        let frame = rate / 50;
        let levels: Vec<_> = input.chunks(frame).map(power).collect();
        let threshold = gate(&levels, sensitivity);
        let mut voiced = levels
            .iter()
            .enumerate()
            .filter(|(_, p)| **p > threshold)
            .map(|(i, _)| i);
        let first = voiced.next().context(SILENCE)?;
        let sixth = voiced.nth(4).context(SILENCE)?;
        let last = voiced.next_back().unwrap_or(sixth);
        // Preserve the acoustic context of short clips with continuous background sound.
        let noisy = levels.iter().filter(|&&p| p < 80. * 80.).count() * 10 < levels.len();
        let samples = if noisy && input.len() <= rate * 10 {
            input
        } else {
            &input[first.saturating_sub(12) * frame..((last + 16) * frame).min(input.len())]
        };
        let peak = samples.iter().map(|x| x.unsigned_abs()).max().unwrap_or(0);
        let gain = ((0.85 * 32767.) / f32::from(peak)).clamp(1., 96.);
        let len = samples.len() * 16000 / rate;
        Ok(Self {
            samples,
            rate,
            gain,
            len,
        })
    }
    fn byte_len(&self) -> usize {
        44 + 2 * self.len.max(17600)
    }
    // Stream mono PCM directly to Whisper. Only the small write buffer is
    // allocated in addition to the original microphone recording.
    fn write(&self, out: impl Write) -> Result<()> {
        let mut out = std::io::BufWriter::with_capacity(16384, out);
        let bytes = u32::try_from(self.byte_len() - 44)?;
        out.write_all(b"RIFF")?;
        out.write_all(&(36 + bytes).to_le_bytes())?;
        out.write_all(b"WAVEfmt ")?;
        out.write_all(&16u32.to_le_bytes())?; // PCM format chunk size
        out.write_all(&1u16.to_le_bytes())?; // linear PCM
        out.write_all(&1u16.to_le_bytes())?; // mono
        out.write_all(&16000u32.to_le_bytes())?;
        out.write_all(&32000u32.to_le_bytes())?; // bytes per second
        out.write_all(&2u16.to_le_bytes())?; // bytes per frame
        out.write_all(&16u16.to_le_bytes())?;
        out.write_all(b"data")?;
        out.write_all(&bytes.to_le_bytes())?;
        for i in 0..self.len {
            let v = if self.rate == 16000 {
                f32::from(self.samples[i])
            } else {
                let a = i * self.rate / 16000;
                let b = ((i + 1) * self.rate / 16000)
                    .max(a + 1)
                    .min(self.samples.len());
                self.samples[a..b]
                    .iter()
                    .map(|&x| f32::from(x))
                    .sum::<f32>()
                    / (b - a) as f32
            };
            out.write_all(&((v * self.gain) as i16).to_le_bytes())?;
        }
        for _ in self.len..17600 {
            out.write_all(&[0, 0])?;
        }
        out.flush()?;
        Ok(())
    }
}
#[cfg(test)]
fn wav(data: &[i16], rate: u32, sensitivity: usize) -> Result<Vec<u8>> {
    let audio = Prepared::new(data, rate, sensitivity)?;
    let mut bytes = Vec::with_capacity(audio.byte_len());
    audio.write(&mut bytes)?;
    Ok(bytes)
}
pub fn transcribe((data, rate): (Vec<i16>, u32), voice: &Voice) -> Result<String> {
    let audio = Prepared::new(&data, rate, voice.sensitivity)?;
    let size = audio.byte_len();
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
    let short_pt = lang == "pt" && voice.quality != Quality::Quick && size <= 44 + 7 * 32000;
    if short_pt {
        command.args(["--prompt","Português do Brasil. Sara, crie uma tarefa. Agende um lembrete para amanhã. Anote, por favor. Agenda, horários, minutos e compromissos."]);
    }
    if voice.quality != Quality::Precise {
        // 50 encoder positions per second, with headroom around speech.
        let frames = size.div_ceil(640) + 160;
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
    let written = audio.write(child.stdin.take().context("Falha de áudio.")?);
    drop(data);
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
    use std::io::Cursor;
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
    fn rejects_stationary_noise_and_invalid_rates() {
        let noise: Vec<_> = (0..48000)
            .map(|i| if i % 2 == 0 { 160 } else { -160 })
            .collect();
        assert!(wav(&noise, 16000, 0).is_err());
        assert!(!speech_ended(&noise, 16000, 0));
        assert!(wav(&noise, 0, 0).is_err());
        assert!(wav(&[], 16000, 0).is_err());
    }
    #[test]
    fn speech_after_fan_and_pause() {
        let mut input = vec![170; 16000];
        input.extend(vec![1200; 16000]);
        input.extend(vec![170; 8000]);
        assert!(!speech_ended(&input, 16000, 0));
        input.extend(vec![170; 16000]);
        assert!(speech_ended(&input, 16000, 0));
        assert!(wav(&input, 16000, 0).is_ok());
    }
    #[test]
    fn weak_voice_and_manual_sensitivity() {
        let mut input = vec![0; 8000];
        for i in 0..50 {
            input.extend(vec![20 + i; 320]);
        }
        input.extend(vec![0; 24000]);
        assert!(speech_ended(&input, 16000, 0));
        assert!(wav(&input, 16000, 0).is_ok());
        assert!(wav(&input, 16000, 2).is_err());
    }
    #[test]
    fn stream_format_and_padding() {
        for rate in [8000, 16000, 22050, 44100, 48000] {
            let mut input = vec![0; rate / 2];
            input[rate / 8..].fill(-1200);
            let bytes = wav(&input, rate as u32, 0).unwrap();
            let reader = hound::WavReader::new(Cursor::new(bytes)).unwrap();
            assert_eq!(reader.spec().sample_rate, 16000);
            assert_eq!(reader.spec().channels, 1);
            assert_eq!(reader.spec().bits_per_sample, 16);
            assert_eq!(reader.duration(), 17600);
            let pcm = reader
                .into_samples::<i16>()
                .map(Result::unwrap)
                .collect::<Vec<_>>();
            assert!(pcm[3000] < 0);
            assert_eq!(pcm[17599], 0);
        }
    }
    #[test]
    fn long_recordings_use_bounded_writes() {
        struct Counter {
            bytes: usize,
        }
        impl Write for Counter {
            fn write(&mut self, slice: &[u8]) -> std::io::Result<usize> {
                assert!(slice.len() <= 16384);
                self.bytes += slice.len();
                Ok(slice.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let data: Vec<i16> = (0..120 * 16000)
            .map(|i| {
                if i % 16000 < 3200 {
                    0
                } else {
                    (i % 3000 - 1500) as i16
                }
            })
            .collect();
        let audio = Prepared::new(&data, 16000, 0).unwrap();
        let mut dst = Counter { bytes: 0 };
        audio.write(&mut dst).unwrap();
        assert_eq!(dst.bytes, audio.byte_len());
        assert_eq!(dst.bytes, 3840044);
    }

    #[test]
    #[ignore = "Requer o conjunto local de WAVs em SARA_AUDIO_SUITE"]
    fn audio_suite() {
        let folder = std::path::PathBuf::from(std::env::var_os("SARA_AUDIO_SUITE").unwrap());
        let mut paths: Vec<_> = std::fs::read_dir(folder)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|s| s == "wav"))
            .collect();
        paths.sort();
        assert!(!paths.is_empty());
        for path in paths {
            let mut r = hound::WavReader::open(&path).unwrap();
            let rate = r.spec().sample_rate;
            assert_eq!(r.spec().channels, 1);
            let input = r.samples::<i16>().collect::<Result<Vec<_>, _>>().unwrap();
            let start = Instant::now();
            let text = transcribe((input, rate), &Voice::default());
            let name = path.file_name().unwrap().to_string_lossy();
            let result = match text {
                Ok(t) => t,
                Err(e) if e.to_string() == SILENCE => format!("ERRO {e}"),
                Err(e) => panic!("{name} {e}"),
            };
            println!("AUDIO\t{name}\t{}\t{result}", start.elapsed().as_millis());
        }
    }
    #[test]
    fn converts() {
        let mut input = vec![6500; 96000];
        input[..10000].fill(0);
        let bytes = wav(&input, 48000, 0).unwrap();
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
