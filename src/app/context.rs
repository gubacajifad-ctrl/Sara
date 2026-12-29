use super::{
    agenda,
    daily::{Forecast, Preferences},
};
use anyhow::{Context, Result};
use serde::Deserialize;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

pub fn forecast(city: &str) -> Result<Forecast> {
    #[derive(Deserialize)]
    struct Place {
        latitude: f64,
        longitude: f64,
        name: String,
        country: String,
    }
    #[derive(Deserialize)]
    struct Search {
        results: Option<Vec<Place>>,
    }
    #[derive(Deserialize)]
    struct Weather {
        daily: Temperatures,
    }
    #[derive(Deserialize)]
    struct Temperatures {
        temperature_2m_max: Vec<f64>,
        temperature_2m_min: Vec<f64>,
        precipitation_probability_max: Vec<Option<u8>>,
    }
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(9))
        .build()?;
    let place = client
        .get("https://geocoding-api.open-meteo.com/v1/search")
        .query(&[("name", city.trim()), ("language", "pt"), ("count", "1")])
        .send()?
        .error_for_status()?
        .json::<Search>()?
        .results
        .and_then(|mut rows| rows.pop())
        .context("Cidade não encontrada")?;
    let daily = client
        .get("https://api.open-meteo.com/v1/forecast")
        .query(&[
            ("latitude", place.latitude.to_string()),
            ("longitude", place.longitude.to_string()),
            ("timezone", "auto".into()),
            ("forecast_days", "1".into()),
            (
                "daily",
                "temperature_2m_min,temperature_2m_max,precipitation_probability_max".into(),
            ),
        ])
        .send()?
        .error_for_status()?
        .json::<Weather>()?
        .daily;
    let low = daily.temperature_2m_min.first().context("Sem mínima")?;
    let high = daily.temperature_2m_max.first().context("Sem máxima")?;
    let rain = daily
        .precipitation_probability_max
        .first()
        .copied()
        .flatten()
        .map(|p| format!(" • {p}% de chuva"))
        .unwrap_or_default();
    Ok(Forecast {
        city: city.to_string(),
        at: agenda::now(),
        text: format!(
            "{}, {} • {low:.0} a {high:.0} °C{rain} • Open-Meteo",
            place.name, place.country
        ),
    })
}

#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBeep(kind: u32) -> i32;
}
pub fn chime() {
    // SAFETY: MB_ICONINFORMATION requests an asynchronous Windows system sound.
    unsafe {
        MessageBeep(0x40);
    }
}
#[repr(C)]
#[derive(Default)]
struct Power {
    ac: u8,
    flag: u8,
    percent: u8,
    saver: u8,
    life: u32,
    full: u32,
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetSystemPowerStatus(status: *mut Power) -> i32;
}
fn battery() -> Option<u8> {
    let mut p = Power::default();
    // SAFETY: Power has the SYSTEM_POWER_STATUS layout and lives through the call.
    let ok = unsafe { GetSystemPowerStatus(&mut p) };
    (ok != 0 && p.ac == 0 && p.percent <= 100 && p.flag & 128 == 0).then_some(p.percent)
}
#[derive(Default)]
pub struct Monitor {
    pub downloads: Option<Downloads>,
    pub scanning: bool,
    low: bool,
    pub next: Option<Instant>,
    pub rest: Option<Instant>,
    pub loading: bool,
    pub reply: Option<usize>,
    pub retry: Option<Instant>,
    pub status: String,
}
#[derive(Default)]
pub struct Downloads {
    files: Option<HashMap<PathBuf, (u64, bool)>>,
}
impl Downloads {
    pub fn scan(&mut self) -> Option<String> {
        let home = std::env::var_os("USERPROFILE")?;
        self.downloads(&PathBuf::from(home).join("Downloads"))
    }
    fn downloads(&mut self, path: &Path) -> Option<String> {
        let mut current = HashMap::new();
        let mut ready = Vec::new();
        for entry in path.read_dir().ok()?.flatten() {
            let file = entry.path();
            let ext = file
                .extension()
                .unwrap_or_default()
                .to_string_lossy()
                .to_lowercase();
            if matches!(
                ext.as_str(),
                "tmp" | "part" | "crdownload" | "download" | "partial" | "opdownload"
            ) {
                continue;
            }
            let Ok(meta) = entry.metadata() else { continue };
            if !meta.is_file() {
                continue;
            }
            let size = meta.len();
            let mut seen = self.files.is_none();
            if let Some(&(last, announced)) = self.files.as_ref().and_then(|m| m.get(&file)) {
                seen = announced;
                if !seen && last == size && size > 0 {
                    ready.push(entry.file_name().to_string_lossy().into_owned());
                    seen = true;
                }
            }
            current.insert(file, (size, seen));
        }
        self.files = Some(current);
        match ready.len() {
            0 => None,
            1 => Some(format!("Download concluído • {}", ready[0])),
            n => Some(format!("{n} downloads concluídos.")),
        }
    }
}
impl Monitor {
    fn power(&mut self, percent: Option<u8>, limit: u8) -> Option<String> {
        let low = percent.is_some_and(|v| v <= limit);
        let notify = low && !self.low;
        self.low = low;
        notify.then(|| {
            format!(
                "Bateria em {}%. Conecte o carregador.",
                percent.unwrap_or_default()
            )
        })
    }
    pub fn check(&mut self, p: &Preferences, now: Instant) -> Vec<String> {
        let mut alerts = Vec::new();
        if p.breaks {
            let period = Duration::from_secs(u64::from(p.interval.max(1)) * 60);
            if *self.rest.get_or_insert(now + period) <= now {
                alerts.push("Hora de levantar e descansar um pouco.".into());
                self.rest = Some(now + period);
            }
        } else {
            self.rest = None;
        }
        if p.battery {
            alerts.extend(self.power(battery(), p.threshold));
        } else {
            self.low = false;
        }
        alerts
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contextual() {
        let mut m = Monitor::default();
        assert!(m.power(Some(17), 20).is_some());
        assert!(m.power(Some(16), 20).is_none());
        m.power(None, 20);
        assert!(m.power(Some(15), 20).is_some());
        let mut downloads = Downloads::default();
        let dir = std::env::temp_dir().join(format!("sara-check-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let file = dir.join("test.part");
        std::fs::write(&file, b"test").unwrap();
        assert!(downloads.downloads(&dir).is_none());
        std::fs::rename(file, dir.join("test.txt")).unwrap();
        assert!(downloads.downloads(&dir).is_none());
        assert!(downloads.downloads(&dir).unwrap().contains("test.txt"));
        assert!(downloads.downloads(&dir).is_none());
        std::fs::remove_file(dir.join("test.txt")).unwrap();
        std::fs::remove_dir(dir).unwrap();
        let p = Preferences {
            breaks: true,
            ..Default::default()
        };
        let at = Instant::now();
        m.check(&p, at);
        assert_eq!(m.check(&p, at + Duration::from_secs(3001)).len(), 1);
    }
    #[test]
    #[ignore = "Consulta pública de teste ao Open-Meteo"]
    fn live_weather() {
        println!("{}", forecast("São Paulo").unwrap().text);
    }
}
