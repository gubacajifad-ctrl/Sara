//! The release script appends the voice files to the PE overlay. Stream each
//! file once on first use. No 260 MB allocation or runtime network dependency.
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    env,
    fs::{self, File},
    io::{Read, Seek, SeekFrom, Write},
    path::PathBuf,
};

const FILES: [&str; 5] = [
    "sara-voz.exe",
    "modelos/base-q8.bin",
    "modelos/tiny-q5.bin",
    "modelos/base.bin",
    "LICENSE.txt",
];
const MANIFEST: &str = env!(
    "SARA_PAYLOAD",
    "Compile o pacote com scripts/publicar-exe.ps1"
);

pub fn directory() -> Result<PathBuf> {
    let id = format!("{:x}", Sha256::digest(MANIFEST));
    Ok(
        PathBuf::from(env::var_os("LOCALAPPDATA").context("Pasta local do Windows indisponível")?)
            .join("SaraRust")
            .join("voz")
            .join(&id[..16]),
    )
}

fn digest(mut input: impl Read, mut output: impl Write) -> Result<String> {
    let mut hasher = Sha256::new();
    let mut buf = vec![0; 65536];
    loop {
        let n = input.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        output.write_all(&buf[..n])?;
    }
    Ok(format!("{:x}", hasher.finalize()))
}

pub fn unpack(check: bool) -> Result<()> {
    let dir = directory()?;
    fs::create_dir_all(dir.join("modelos"))?;
    let mut exe = File::open(env::current_exe()?)?;
    let mut end = exe.metadata()?.len();
    let entries = MANIFEST.split(',').collect::<Vec<_>>();
    ensure!(entries.len() == FILES.len(), "Pacote incompleto.");
    for (file, entry) in FILES.into_iter().zip(entries).rev() {
        let (len, hash) = entry.split_once(':').context("Índice de voz inválido")?;
        let size = len.parse::<u64>()?;
        end = end.checked_sub(size).context("Download incompleto")?;
        let path = dir.join(file);
        if path.metadata().is_ok_and(|m| m.len() == size)
            && (!check && file.ends_with(".bin")
                || digest(File::open(&path)?, std::io::sink())? == hash)
        {
            continue;
        }
        exe.seek(SeekFrom::Start(end))?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let result = (|| -> Result<()> {
            let output = File::create_new(&tmp)?;
            let actual = digest((&mut exe).take(size), output)?;
            ensure!(
                actual == hash,
                "Download danificado. Baixe a Sara novamente."
            );
            fs::rename(&tmp, &path)?;
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        result.with_context(|| format!("Falha ao preparar {file}"))?;
    }
    Ok(())
}
