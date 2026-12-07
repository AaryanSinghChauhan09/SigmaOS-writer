#![forbid(unsafe_code)]
#![allow(non_snake_case)]

//! SigmaOS Writer integration component
//!
//! Provides LibreOffice Writer configuration and document management for SigmaOS.

use std::path::PathBuf;

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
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
            config_path: home_dir().join(".config/libreoffice/4/user"),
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
}

/// Check if LibreOffice Writer is installed
pub fn is_writer_installed() -> bool {
    std::process::Command::new("libreoffice")
        .arg("--writer")
        .arg("--version")
        .output()
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_writer_config_default() {
        let config = WriterConfig::new();
        assert_eq!(
            config.config_path,
            home_dir().join(".config/libreoffice/4/user")
        );
    }
}
