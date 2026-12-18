//! Reproducción delegada en mpv o VLC (proceso externo).

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::model::StreamHeaders;
use crate::tr;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerChoice {
    /// mpv si está instalado; si no, VLC.
    #[default]
    Auto,
    Mpv,
    Vlc,
    Custom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Flavor {
    Mpv,
    Vlc,
    Other,
}

#[derive(Clone, Debug, Default)]
pub struct Detected {
    pub mpv: Option<PathBuf>,
    pub vlc: Option<PathBuf>,
}

impl Detected {
    pub fn scan() -> Self {
        Self {
            mpv: find_mpv(),
            vlc: find_vlc(),
        }
    }
}

fn exe(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_owned()
    }
}

fn which(name: &str) -> Option<PathBuf> {
    let file = exe(name);
    std::env::var_os("PATH").and_then(|paths| {
        std::env::split_paths(&paths)
            .map(|dir| dir.join(&file))
            .find(|p| p.is_file())
    })
}

fn first_existing(candidates: impl IntoIterator<Item = PathBuf>) -> Option<PathBuf> {
    candidates.into_iter().find(|p| p.is_file())
}

fn env_path(var: &str, rest: &str) -> Option<PathBuf> {
    std::env::var_os(var).map(|v| Path::new(&v).join(rest))
}

fn find_mpv() -> Option<PathBuf> {
    which("mpv").or_else(|| {
        first_existing(
            [
                env_path("ProgramFiles", r"mpv\mpv.exe"),
                env_path("LOCALAPPDATA", r"Programs\mpv\mpv.exe"),
                env_path("USERPROFILE", r"scoop\apps\mpv\current\mpv.exe"),
                Some(PathBuf::from(r"C:\ProgramData\chocolatey\bin\mpv.exe")),
                Some(PathBuf::from("/opt/homebrew/bin/mpv")),
                Some(PathBuf::from("/usr/local/bin/mpv")),
                Some(PathBuf::from("/Applications/mpv.app/Contents/MacOS/mpv")),
            ]
            .into_iter()
            .flatten(),
        )
    })
}

fn find_vlc() -> Option<PathBuf> {
    which("vlc").or_else(|| {
        first_existing(
            [
                env_path("ProgramFiles", r"VideoLAN\VLC\vlc.exe"),
                env_path("ProgramFiles(x86)", r"VideoLAN\VLC\vlc.exe"),
                Some(PathBuf::from("/Applications/VLC.app/Contents/MacOS/VLC")),
            ]
            .into_iter()
            .flatten(),
        )
    })
}

fn resolve(
    choice: PlayerChoice,
    custom: &str,
    detected: &Detected,
) -> Result<(Flavor, PathBuf), String> {
    let missing = |name: &str| {
        tr!(
            "No encuentro {name}. Instálalo o indica la ruta en Ajustes.",
            "{name} isn't installed. Install it or set its path in Settings."
        )
    };
    match choice {
        PlayerChoice::Auto => detected
            .mpv
            .clone()
            .map(|p| (Flavor::Mpv, p))
            .or_else(|| detected.vlc.clone().map(|p| (Flavor::Vlc, p)))
            .ok_or_else(|| {
                missing(if crate::i18n::english() {
                    "mpv or VLC"
                } else {
                    "mpv ni VLC"
                })
            }),
        PlayerChoice::Mpv => detected
            .mpv
            .clone()
            .map(|p| (Flavor::Mpv, p))
            .ok_or_else(|| missing("mpv")),
        PlayerChoice::Vlc => detected
            .vlc
            .clone()
            .map(|p| (Flavor::Vlc, p))
            .ok_or_else(|| missing("VLC")),
        PlayerChoice::Custom => {
            let p = PathBuf::from(custom.trim());
            if custom.trim().is_empty() || !p.is_file() {
                return Err(tr!(
                    "La ruta del reproductor personalizado no existe.",
                    "The custom player path doesn't exist."
                ));
            }
            let stem = p
                .file_stem()
                .map(|s| s.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            let flavor = match stem.as_str() {
                "mpv" | "mpvnet" => Flavor::Mpv,
                "vlc" => Flavor::Vlc,
                _ => Flavor::Other,
            };
            Ok((flavor, p))
        }
    }
}

/// Abre `url` en el reproductor. Devuelve el nombre del reproductor usado.
pub fn play(
    choice: PlayerChoice,
    custom: &str,
    detected: &Detected,
    url: &str,
    title: &str,
    headers: &StreamHeaders,
) -> Result<String, String> {
    let url = url.trim();
    // Las URLs vienen de listas de terceros: nunca dejar que se lean como opciones.
    if url.is_empty() || url.starts_with('-') {
        return Err(tr!("URL de stream no válida.", "Invalid stream URL."));
    }

    let (flavor, path) = resolve(choice, custom, detected)?;
    let mut cmd = Command::new(&path);
    match flavor {
        Flavor::Mpv => {
            cmd.arg("--force-window=immediate");
            cmd.arg(format!("--force-media-title={title}"));
            if let Some(ua) = &headers.user_agent {
                cmd.arg(format!("--user-agent={ua}"));
            }
            if let Some(r) = &headers.referrer {
                cmd.arg(format!("--referrer={r}"));
            }
            cmd.arg("--").arg(url);
        }
        Flavor::Vlc => {
            cmd.arg(format!("--meta-title={title}"));
            if let Some(ua) = &headers.user_agent {
                cmd.arg(format!("--http-user-agent={ua}"));
            }
            if let Some(r) = &headers.referrer {
                cmd.arg(format!("--http-referrer={r}"));
            }
            cmd.arg(url);
        }
        Flavor::Other => {
            cmd.arg(url);
        }
    }

    let shown = path.display();
    cmd.spawn().map_err(|e| {
        tr!(
            "No se pudo abrir {shown}: {e}",
            "Couldn't open {shown}: {e}"
        )
    })?;

    Ok(match flavor {
        Flavor::Mpv => "mpv".to_owned(),
        Flavor::Vlc => "VLC".to_owned(),
        Flavor::Other => path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
    })
}
