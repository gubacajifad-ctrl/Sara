#![windows_subsystem = "windows"]
mod app;
mod platform;
#[cfg(all(feature = "portable", not(any(test, feature = "bench-voice"))))]
mod portable;

fn voice_dir() -> anyhow::Result<std::path::PathBuf> {
    #[cfg(any(test, feature = "bench-voice"))]
    return Ok(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("voz"));
    #[cfg(all(feature = "portable", not(any(test, feature = "bench-voice"))))]
    return portable::directory();
    #[cfg(not(any(test, feature = "bench-voice", feature = "portable")))]
    Ok(std::env::current_exe()?.with_file_name("voz"))
}

fn start() -> anyhow::Result<()> {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--cancel-alerts")) {
        return app::wake::uninstall();
    }
    if !app::wake::first_instance()? {
        return Ok(());
    }
    #[cfg(all(feature = "portable", not(any(test, feature = "bench-voice"))))]
    {
        let check =
            std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--verificar-voz"));
        portable::unpack(check)?;
        if check {
            return Ok(());
        }
    }
    platform::run(app::data::Data::load()?)
}

fn main() {
    #[cfg(feature = "bench-voice")]
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--bench-voice")) {
        app::benchmark();
        platform::run(app::data::Data::default()).expect("Janela do benchmark");
        return;
    }
    if let Err(e) = start() {
        if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--verificar-voz")) {
            std::process::exit(1);
        }
        rfd::MessageDialog::new()
            .set_title("Sara")
            .set_description(format!("Não consegui iniciar a Sara. {e:#}"))
            .show();
    }
}
