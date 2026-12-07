#![forbid(unsafe_code)]
#![allow(non_snake_case)]

//! SigmaOS Writer integration component
//!
//! Locates LibreOffice Writer (native `libreoffice`/`soffice` or the
//! `org.libreoffice.LibreOffice` Flatpak), reports its version, launches it
//! in Writer mode with document files, and manages the per-user template
//! directory Writer scans at startup.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Errors returned by Writer integration operations.
#[derive(Debug)]
pub enum WriterError {
    /// LibreOffice could not be found on this system.
    NotInstalled,
    /// A filesystem or process operation failed.
    Io(std::io::Error),
}

impl std::fmt::Display for WriterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotInstalled => write!(
                f,
                "libreoffice not installed (looked for 'libreoffice'/'soffice' on PATH and org.libreoffice.LibreOffice flatpak)"
            ),
            Self::Io(e) => write!(f, "io error: {e}"),
        }
    }
}

impl std::error::Error for WriterError {}

impl From<std::io::Error> for WriterError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// Result alias for Writer integration operations.
pub type WriterResult<T> = Result<T, WriterError>;

fn xdg_config_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("/tmp/.config"))
}

/// How LibreOffice is installed on this system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OfficeBackend {
    /// `libreoffice` or `soffice` resolved on `PATH`.
    Native(PathBuf),
    /// `org.libreoffice.LibreOffice` installed as a Flatpak.
    Flatpak,
}

/// Writer configuration
#[derive(Debug, Clone)]
pub struct WriterConfig {
    pub config_path: PathBuf,
    pub template_path: PathBuf,
}

impl Default for WriterConfig {
    fn default() -> Self {
        Self {
            config_path: xdg_config_dir().join("libreoffice/4/user"),
            template_path: PathBuf::from("/usr/share/libreoffice/share/template"),
        }
    }
}

impl WriterConfig {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn with_config_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.config_path = path.into();
        self
    }
    pub fn with_template_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.template_path = path.into();
        self
    }

    /// Per-user Writer template directory (`Template/<locale>/writer`).
    pub fn user_template_dir(&self) -> PathBuf {
        self.config_path.join("Template/common/writer")
    }

    /// List `.ott`/`.ottx` text-document templates in the configured
    /// template path. Missing directory yields an empty list.
    pub fn list_templates(&self) -> WriterResult<Vec<PathBuf>> {
        list_by_ext(&self.template_path, &["ott", "ottx"])
    }

    /// List templates in the per-user template directory.
    pub fn list_user_templates(&self) -> WriterResult<Vec<PathBuf>> {
        list_by_ext(&self.user_template_dir(), &["ott", "ottx"])
    }
}

/// A located LibreOffice installation, bound to Writer mode.
#[derive(Debug, Clone)]
pub struct Writer {
    backend: OfficeBackend,
}

impl Writer {
    /// Detect LibreOffice: `libreoffice` then `soffice` on PATH, then the
    /// `org.libreoffice.LibreOffice` Flatpak.
    pub fn detect() -> WriterResult<Self> {
        for name in ["libreoffice", "soffice"] {
            if let Ok(path) = find_on_path(name) {
                return Ok(Self {
                    backend: OfficeBackend::Native(path),
                });
            }
        }
        if flatpak_installed("org.libreoffice.LibreOffice") {
            return Ok(Self {
                backend: OfficeBackend::Flatpak,
            });
        }
        Err(WriterError::NotInstalled)
    }

    /// Whether any LibreOffice installation is present.
    pub fn is_installed() -> bool {
        Self::detect().is_ok()
    }

    /// The resolved backend.
    pub fn backend(&self) -> &OfficeBackend {
        &self.backend
    }

    /// Query `libreoffice --version` and return the first non-empty line.
    pub fn version(&self) -> WriterResult<String> {
        let output = self.base_command().arg("--version").output()?;
        let text = String::from_utf8_lossy(&output.stdout);
        text.lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .map(str::to_owned)
            .ok_or(WriterError::NotInstalled)
    }

    /// Launch Writer, optionally opening document files (`.odt`, `.docx`,
    /// `.rtf`, ...). Returns the child process handle.
    pub fn launch(&self, files: &[impl AsRef<Path>]) -> WriterResult<std::process::Child> {
        let mut cmd = self.base_command();
        cmd.arg("--writer");
        for file in files {
            cmd.arg(file.as_ref());
        }
        Ok(cmd.spawn()?)
    }

    fn base_command(&self) -> Command {
        match &self.backend {
            OfficeBackend::Native(path) => Command::new(path),
            OfficeBackend::Flatpak => {
                let mut cmd = Command::new("flatpak");
                cmd.args(["run", "org.libreoffice.LibreOffice"]);
                cmd
            }
        }
    }
}

fn find_on_path(name: &str) -> std::io::Result<PathBuf> {
    let path_var = std::env::var_os("PATH").unwrap_or_default();
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        format!("{name} not found on PATH"),
    ))
}

fn flatpak_installed(app_id: &str) -> bool {
    Command::new("flatpak")
        .args(["info", "--user", app_id])
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
        || Command::new("flatpak")
            .args(["info", app_id])
            .output()
            .map(|out| out.status.success())
            .unwrap_or(false)
}

fn list_by_ext(dir: &Path, exts: &[&str]) -> WriterResult<Vec<PathBuf>> {
    let mut out = Vec::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_file()
            && path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| exts.contains(&e))
        {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default_paths() {
        let config = WriterConfig::new();
        assert!(config.config_path.ends_with("libreoffice/4/user"));
        assert_eq!(
            config.template_path,
            PathBuf::from("/usr/share/libreoffice/share/template")
        );
    }

    #[test]
    fn test_user_template_dir() {
        let config = WriterConfig::new().with_config_path("/tmp/lo");
        assert_eq!(
            config.user_template_dir(),
            PathBuf::from("/tmp/lo/Template/common/writer")
        );
    }

    #[test]
    fn test_list_templates_filters_ott() {
        let tmp = std::env::temp_dir().join(format!("writer-tpl-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(tmp.join("default.ott"), b"x").unwrap();
        std::fs::write(tmp.join("slides.otp"), b"x").unwrap();
        let config = WriterConfig::new().with_template_path(&tmp);
        let templates = config.list_templates().unwrap();
        assert_eq!(templates.len(), 1);
        assert!(templates[0].ends_with("default.ott"));
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn test_list_templates_missing_dir_empty() {
        let config = WriterConfig::new().with_template_path("/nonexistent/writer-templates-xyz");
        assert!(config.list_templates().unwrap().is_empty());
    }

    #[test]
    fn test_builder_methods() {
        let config = WriterConfig::new()
            .with_config_path("/a")
            .with_template_path("/b");
        assert_eq!(config.config_path, PathBuf::from("/a"));
        assert_eq!(config.template_path, PathBuf::from("/b"));
    }
}
