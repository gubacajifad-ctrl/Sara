//! One interactive task per Windows user. No polling service or saved password.
use super::agenda::{Task, now};
use anyhow::{Context, Result, ensure};
use chrono::{NaiveDateTime, TimeDelta, Timelike};
use std::{os::windows::process::CommandExt, path::PathBuf, process::Command};
use windows_sys::Win32::{
    Foundation::{ERROR_ALREADY_EXISTS, GetLastError},
    System::Threading::CreateMutexW,
};

fn name() -> String {
    let path = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let id = path.bytes().fold(0xcbf29ce484222325_u64, |a, b| {
        (a ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    format!("Sara-Lembretes-{id:016x}")
}
pub fn first_instance() -> Result<bool> {
    let mutex: Vec<_> = format!("Local\\{}\0", name()).encode_utf16().collect();
    // The OS releases the handle on process exit. No ownership or wait is required.
    unsafe {
        let handle = CreateMutexW(std::ptr::null(), 0, mutex.as_ptr());
        if handle.is_null() {
            return Err(std::io::Error::last_os_error().into());
        }
        Ok(GetLastError() != ERROR_ALREADY_EXISTS)
    }
}
fn scheduler() -> Result<Command> {
    let system = std::env::var_os("SystemRoot").context("Windows não encontrado")?;
    let mut cmd = Command::new(PathBuf::from(system).join("System32/schtasks.exe"));
    cmd.creation_flags(0x08000000);
    Ok(cmd)
}
fn delete(task: &str) -> Result<()> {
    let result = scheduler()?.args(["/Delete", "/TN", task, "/F"]).output()?;
    if !result.status.success() {
        ensure!(
            !scheduler()?
                .args(["/Query", "/TN", task])
                .output()?
                .status
                .success(),
            "Erro ao cancelar aviso"
        );
    }
    Ok(())
}
pub fn uninstall() -> Result<()> {
    delete(&name())
}
fn register(task: &str, at: NaiveDateTime, args: &str) -> Result<()> {
    let exe = std::env::current_exe()?;
    let path = exe
        .to_str()
        .context("Caminho inválido")?
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let boundary = at.format("%Y-%m-%dT%H:%M:%S");
    let xml = format!(
        r#"<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
<RegistrationInfo><Description>Avisar sobre o próximo lembrete da Sara.</Description></RegistrationInfo>
<Triggers><TimeTrigger><StartBoundary>{boundary}</StartBoundary></TimeTrigger></Triggers>
<Principals><Principal id="User"><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel></Principal></Principals>
<Settings><MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy><DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries><StopIfGoingOnBatteries>false</StopIfGoingOnBatteries><StartWhenAvailable>true</StartWhenAvailable><ExecutionTimeLimit>PT0S</ExecutionTimeLimit></Settings>
<Actions Context="User"><Exec><Command>{path}</Command><Arguments>{args}</Arguments></Exec></Actions></Task>"#
    );
    let file = std::env::temp_dir().join(format!("{task}-{}.xml", std::process::id()));
    let mut cmd = scheduler()?;
    let bytes: Vec<_> = std::iter::once(0xfeff)
        .chain(xml.encode_utf16())
        .flat_map(u16::to_le_bytes)
        .collect();
    std::fs::write(&file, bytes)?;
    let out = cmd
        .args(["/Create", "/F", "/TN", task, "/XML"])
        .arg(&file)
        .output();
    let _ = std::fs::remove_file(file);
    let out = out?;
    ensure!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(())
}

#[derive(Default)]
pub struct Alarm {
    next: Option<NaiveDateTime>,
    pub failed: bool,
}
impl Alarm {
    pub fn new(fired: bool) -> Self {
        Self {
            next: fired.then(now),
            failed: false,
        }
    }
    pub fn deadline(&self) -> Option<NaiveDateTime> {
        self.next
    }
    pub fn sync(&mut self, tasks: &[Task]) {
        if cfg!(test) || cfg!(feature = "bench-voice") {
            return;
        }
        let at = now();
        let target = tasks.iter().filter_map(|t| t.upcoming(at)).min();
        if target == self.next && !self.failed {
            return;
        }
        self.next = target;
        let result = if let Some(t) = target {
            // Round up to the next second so Windows never wakes before the alert.
            let second = if t.nanosecond() > 0 {
                t + TimeDelta::seconds(1)
            } else {
                t
            };
            register(&name(), second, "--alert")
        } else {
            uninstall()
        };
        self.failed = result.is_err();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{MINI, Pet, agenda::Repeat, data::Data};
    use egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, pos2};
    fn signal() -> PathBuf {
        std::env::current_exe().unwrap().with_extension("alarm-ok")
    }
    #[test]
    fn delivery() {
        let ctx = Context::default();
        let mut data = Data::default();
        let due = now() - TimeDelta::seconds(1);
        data.tasks.push(Task {
            title: "Regar as plantas".into(),
            day: Some(due.date()),
            time: Some(due.time()),
            reminder: true,
            repeat: Repeat::Daily,
            ..Default::default()
        });
        let mut app = Pet::new(&ctx, data);
        app.popup = Some(std::time::Instant::now());
        assert!(!app.finished());
        for press in [None, Some(true), Some(false)] {
            let pos = pos2(138., 78.);
            let mut events = vec![Event::PointerMoved(pos)];
            if let Some(pressed) = press {
                events.push(Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                })
            }
            let frame = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, MINI.into())),
                    events,
                    ..Default::default()
                },
                |ui| app.update(ui),
            );
            if press.is_none() {
                assert!(frame.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.text().contains("Regar as plantas"))))
            }
        }
        assert!(app.finished());
        assert_eq!(
            Data::load().unwrap().tasks[0].due(),
            Some(due + TimeDelta::days(1))
        );
        std::fs::remove_file(Data::path().unwrap()).unwrap();
        if std::env::args().any(|v| v == "--exact") {
            std::fs::write(signal(), b"ok").unwrap()
        }
    }
    #[test]
    #[ignore = "Registra uma tarefa temporária de teste no Agendador do Windows"]
    fn timed_launch() {
        let task = format!("Sara-Test-{}", std::process::id());
        let _ = std::fs::remove_file(signal());
        register(
            &task,
            now() + TimeDelta::seconds(10),
            "--exact app::wake::tests::delivery",
        )
        .unwrap();
        for _ in 0..80 {
            if signal().is_file() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        delete(&task).unwrap();
        assert!(signal().is_file(), "O Agendador não executou a entrega");
        std::fs::remove_file(signal()).unwrap()
    }
}
