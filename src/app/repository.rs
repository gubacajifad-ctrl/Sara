//! Read-only study of a public repository, initiated by the user.
use anyhow::{Context, Result, ensure};
use std::{
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
};

pub fn target(root: &Path, name: &str) -> Result<PathBuf> {
    ensure!(
        super::skills::valid_repo(name),
        "Use /clonar autor/projeto sem URL nem parâmetros."
    );
    let dest = root
        .canonicalize()?
        .join(format!("estudo-{}", name.replace('/', "-")));
    ensure!(
        !dest.try_exists()?,
        "A pasta de estudo já existe. Nada foi substituído."
    );
    Ok(dest)
}
pub fn download(dest: &Path, name: &str) -> Result<String> {
    ensure!(super::skills::valid_repo(name), "Repositório inválido.");
    let git = [("ProgramFiles", "Git"), ("LOCALAPPDATA", "Programs\\Git")]
        .iter()
        .filter_map(|(var, path)| {
            std::env::var_os(var).map(|d| PathBuf::from(d).join(path).join("cmd\\git.exe"))
        })
        .find(|p| p.is_file())
        .context("Instale o Git para Windows para clonar.")?;
    let url = format!("https://github.com/{name}.git");
    // An atomic reservation avoids overwriting existing files.
    std::fs::create_dir(dest)?;
    let mut command = Command::new(&git);
    command
        .current_dir(dest)
        .creation_flags(0x08000000)
        .env_clear()
        .env("PATH", git.parent().unwrap())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "NUL")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ALLOW_PROTOCOL", "https")
        .env(
            "GIT_CEILING_DIRECTORIES",
            dest.parent().context("Pasta inválida")?,
        );
    for key in ["SystemRoot", "TEMP", "TMP"] {
        if let Some(value) = std::env::var_os(key) {
            command.env(key, value);
        }
    }
    let status = command
        .args([
            "-c",
            "credential.helper=",
            "-c",
            "core.hooksPath=NUL",
            "-c",
            "http.followRedirects=false",
            "-c",
            "http.lowSpeedLimit=100",
            "-c",
            "http.lowSpeedTime=30",
            "clone",
            "--template=",
            "--depth=1",
            "--no-tags",
            "--single-branch",
            "--no-checkout",
            "--",
            &url,
            ".",
        ])
        .output()?;
    ensure!(
        status.status.success() && dest.join(".git/HEAD").is_file(),
        "Falha ao clonar. Confira conexão e acesso público. Pasta reservada em {}.",
        dest.display()
    );
    Ok(format!(
        "Clone raso de {name} em {}. Sem checkout nem execução. Confira a licença antes de reutilizar.",
        dest.display()
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn path_validation() {
        for bad in [
            "../x",
            "user/../x",
            "user/repo --help",
            "user/a:b",
            "--url/name",
            "x/abc\\def",
            "x/repo\n",
        ] {
            assert!(target(&std::env::temp_dir(), bad).is_err())
        }
        let root = std::env::temp_dir().join(format!("sara-study-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let dir = target(&root, "owner/project").unwrap();
        std::fs::create_dir(&dir).unwrap();
        assert!(target(&root, "owner/project").is_err());
        std::fs::remove_dir(dir).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
    #[test]
    #[ignore = "clona o repositório público em pasta de teste"]
    fn public_clone() {
        let name = "octocat/Hello-World";
        let root = std::env::temp_dir().join(format!("sara-public-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let dest = target(&root, name).unwrap();
        download(&dest, name).unwrap();
        assert!(!dest.join("README").exists());
        assert!(dest.starts_with(root.canonicalize().unwrap()));
        std::fs::remove_dir_all(dest).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}
