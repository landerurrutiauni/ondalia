//! Ondalia se actualiza sola: descarga la versión nueva, comprueba que la ha
//! publicado el proyecto y la pone en el sitio de la que está abierta.
//!
//! Con cada versión se publica `update.json`, con el número de versión y la
//! huella de cada archivo, y su firma `update.json.sig`. La clave para firmar
//! solo está en los secretos de GitHub; aquí va la pública (`update.pub`).
//! Si la firma, la versión o la huella no cuadran, no se instala nada.
//!
//! - **Instalada:** se ejecuta el instalador nuevo, que cierra, sustituye y
//!   vuelve a abrir la app.
//! - **Portátil:** un programa abierto no puede sustituirse entero, porque
//!   tiene cargadas las DLL de `vlc`. La versión nueva se descomprime al lado
//!   y se abre con [`FINISH`]: espera a que se cierre la vieja, cambia los
//!   archivos (o los deja como estaban, si algo falla) y abre la app.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use minisign_verify::{PublicKey, Signature};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::{tr, update};

const PUBLIC_KEY: &str = include_str!("../update.pub");
const DOWNLOADS: &str = "https://github.com/landerurrutiauni/ondalia/releases/download";

/// Lo que se publica con cada versión (ver `.github/workflows/release.yml`).
pub const MANIFEST: &str = "update.json";
pub const SIGNATURE: &str = "update.json.sig";
const SETUP: &str = "Ondalia-setup-windows-x64.exe";
const PORTABLE: &str = "Ondalia-portable-windows-x64.zip";

/// `Ondalia.exe --finish-update <pid de la vieja> <nombre de su .exe>`. La
/// llama la versión vieja y la atiende la nueva: no se puede cambiar sin
/// romper la actualización desde las versiones ya publicadas.
const FINISH: &str = "--finish-update";
/// Con esto se reabre la versión de antes si no se ha podido cambiar, para que
/// lo diga. Tampoco se puede cambiar, por lo mismo.
const FAILED: &str = "--update-failed";
/// Carpeta de trabajo de la versión portátil, junto al programa. Sigue con el
/// número de proceso de quien la usa, para que otra Ondalia abierta a la vez no
/// se la borre (ver [`clean_up`]), y el del intento: `.ondalia-update-1234-0`.
const WORK_PREFIX: &str = ".ondalia-update-";
/// Carpeta temporal donde se descarga el instalador, con el mismo final.
const TEMP_PREFIX: &str = "ondalia-update-";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Installed,
    Portable,
}

/// Cómo está puesta la copia de la carpeta `dir`; `None` si es otra cosa (una
/// compilación de desarrollo, por ejemplo).
fn kind(dir: &Path) -> Option<Kind> {
    if dir.join("uninstall.exe").is_file() {
        Some(Kind::Installed)
    } else if dir.join("vlc").join("libvlc.dll").is_file() {
        Some(Kind::Portable)
    } else {
        None
    }
}

fn app_dir() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.to_owned())
}

/// ¿Puede esta copia actualizarse sola?
pub fn supported() -> bool {
    cfg!(windows) && app_dir().is_some_and(|dir| kind(&dir).is_some())
}

#[derive(Debug, Deserialize)]
struct Manifest {
    version: String,
    files: HashMap<String, FileInfo>,
}

#[derive(Clone, Debug, Deserialize)]
struct FileInfo {
    size: u64,
    sha256: String,
}

/// El contenido de `update.json`, si la firma es buena. La clave y la firma
/// van en base64, como las escribe `tauri signer`.
fn verify(json: &[u8], signature: &[u8], public_key: &str) -> Option<Manifest> {
    let unwrap = |b64: &[u8]| {
        let bytes = STANDARD.decode(b64.trim_ascii()).ok()?;
        String::from_utf8(bytes).ok()
    };
    let key = PublicKey::decode(&unwrap(public_key.as_bytes())?).ok()?;
    let signature = Signature::decode(&unwrap(signature)?).ok()?;
    key.verify(json, &signature, false).ok()?;
    serde_json::from_slice(json).ok()
}

/// Versión nueva descargada y comprobada, a falta de ponerla.
#[derive(Debug)]
pub enum Ready {
    Installer(PathBuf),
    /// Carpeta de trabajo, dentro de la de la portátil. Lo nuevo está en `new`.
    Portable(PathBuf),
}

/// Descarga y comprueba la versión `version`. `progress` recibe los bytes
/// descargados y el total. Devuelve `None` si se cancela.
///
/// `api` es la dirección de `IPTV_UPDATE_URL`, solo para las pruebas: los
/// archivos se piden entonces a ese mismo servidor.
pub fn download(
    version: &str,
    api: Option<&str>,
    progress: impl Fn(u64, u64),
    cancel: &AtomicBool,
) -> Result<Option<Ready>, String> {
    let dir = app_dir().ok_or_else(cannot_write)?;
    let kind = kind(&dir).ok_or_else(cannot_write)?;
    let base = match api.and_then(|a| a.rsplit_once('/')) {
        Some((server, _)) => format!("{server}/download/v{version}"),
        None => format!("{DOWNLOADS}/v{version}"),
    };
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .user_agent(concat!("Ondalia/", env!("CARGO_PKG_VERSION")))
        .build()
        .into();

    let json = fetch(&agent, &format!("{base}/{MANIFEST}"))?;
    let signature = fetch(&agent, &format!("{base}/{SIGNATURE}"))?;
    let manifest = verify(&json, &signature, PUBLIC_KEY).ok_or_else(not_trusted)?;
    // La versión va firmada: así nadie puede hacer pasar por nueva una
    // versión antigua, que también tiene su firma buena.
    if manifest.version != version || !update::newer(version, env!("CARGO_PKG_VERSION")) {
        return Err(not_trusted());
    }

    // Una carpeta por intento: uno cancelado con la red atascada puede tardar en
    // enterarse, y no debe tocar la del siguiente.
    static ATTEMPT: AtomicU32 = AtomicU32::new(0);
    let id = format!(
        "{}-{}",
        std::process::id(),
        ATTEMPT.fetch_add(1, Ordering::Relaxed)
    );
    let (name, work) = match kind {
        Kind::Installed => (
            SETUP,
            std::env::temp_dir().join(format!("{TEMP_PREFIX}{id}")),
        ),
        Kind::Portable => (PORTABLE, dir.join(format!("{WORK_PREFIX}{id}"))),
    };
    let info = manifest.files.get(name).ok_or_else(not_trusted)?;
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).map_err(|_| cannot_write())?;
    let file = work.join(name);
    let url = format!("{base}/{name}");
    let done = fetch_file(&agent, &url, info, &file, progress, cancel).and_then(|complete| {
        if !complete {
            return Ok(None);
        }
        if kind == Kind::Installed {
            return Ok(Some(Ready::Installer(file.clone())));
        }
        extract(&file, &work.join("new")).map_err(|_| cannot_write())?;
        let _ = fs::remove_file(&file);
        if cancel.load(Ordering::Relaxed) {
            return Ok(None);
        }
        Ok(Some(Ready::Portable(work.clone())))
    });
    if !matches!(done, Ok(Some(_))) {
        let _ = fs::remove_dir_all(&work);
    }
    done
}

/// Un archivo pequeño, entero.
fn fetch(agent: &ureq::Agent, url: &str) -> Result<Vec<u8>, String> {
    let mut resp = agent.get(url).call().map_err(|_| download_failed())?;
    resp.body_mut()
        .with_config()
        .limit(1024 * 1024)
        .read_to_vec()
        .map_err(|_| download_failed())
}

/// Descarga `url` en `to` y comprueba el tamaño y la huella. Devuelve `false`
/// si se cancela.
fn fetch_file(
    agent: &ureq::Agent,
    url: &str,
    info: &FileInfo,
    to: &Path,
    progress: impl Fn(u64, u64),
    cancel: &AtomicBool,
) -> Result<bool, String> {
    let resp = agent.get(url).call().map_err(|_| download_failed())?;
    let mut body = resp
        .into_body()
        .into_with_config()
        .limit(info.size + 1)
        .reader();
    let mut out = File::create(to).map_err(|_| cannot_write())?;
    let mut hash = Sha256::new();
    let mut buf = vec![0; 128 * 1024];
    let mut done = 0;
    let mut told = Instant::now();
    progress(0, info.size);
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Ok(false);
        }
        let n = body.read(&mut buf).map_err(|_| download_failed())?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
        out.write_all(&buf[..n]).map_err(|_| cannot_write())?;
        done += n as u64;
        if told.elapsed() >= Duration::from_millis(100) {
            told = Instant::now();
            progress(done, info.size);
        }
    }
    out.sync_all().map_err(|_| cannot_write())?;
    if done < info.size {
        return Err(download_failed());
    }
    let hash: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if done != info.size || !hash.eq_ignore_ascii_case(&info.sha256) {
        return Err(not_trusted());
    }
    progress(done, info.size);
    Ok(true)
}

/// Descomprime la portátil en `to`, sin la carpeta `Ondalia` que lo envuelve.
fn extract(zip: &Path, to: &Path) -> io::Result<()> {
    let mut archive = zip::ZipArchive::new(File::open(zip)?)?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let path = entry.enclosed_name().ok_or(io::ErrorKind::InvalidData)?;
        let path: PathBuf = path.components().skip(1).collect();
        if entry.is_dir() || path.as_os_str().is_empty() {
            continue;
        }
        let path = to.join(path);
        fs::create_dir_all(path.parent().ok_or(io::ErrorKind::InvalidData)?)?;
        io::copy(&mut entry, &mut File::create(path)?)?;
    }
    if to.join("Ondalia.exe").is_file() && kind(to) == Some(Kind::Portable) {
        Ok(())
    } else {
        Err(io::ErrorKind::InvalidData.into())
    }
}

impl Ready {
    /// Deja en marcha el cambio. Después hay que cerrar la app cuanto antes.
    pub fn launch(&self) -> Result<(), String> {
        match self {
            // /P: sin preguntas, con una barra de progreso. /UPDATE: conserva
            // los accesos directos como estén. /R: abre la app al acabar.
            Ready::Installer(setup) => Command::new(setup).args(["/P", "/UPDATE", "/R"]).spawn(),
            Ready::Portable(work) => {
                let exe = std::env::current_exe().map_err(|_| cannot_write())?;
                Command::new(work.join("new").join("Ondalia.exe"))
                    .arg(FINISH)
                    .arg(std::process::id().to_string())
                    .arg(exe.file_name().unwrap_or(OsStr::new("Ondalia.exe")))
                    .current_dir(work.parent().unwrap_or(work))
                    .spawn()
            }
        }
        .map(|_| ())
        .map_err(|_| cannot_write())
    }
}

/// Si este proceso es la versión nueva de una portátil que se está
/// actualizando, hace el cambio y devuelve `true`: no hay que abrir la app.
pub fn finish_if_asked() -> bool {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(OsStr::new(FINISH)) {
        return false;
    }
    let pid = args.next().and_then(|a| a.to_str()?.parse().ok());
    let exe_name = args.next().unwrap_or_else(|| "Ondalia.exe".into());
    // Está en <carpeta de la app>/<carpeta de trabajo>/new/Ondalia.exe.
    let work = app_dir().and_then(|new| Some(new.parent()?.to_owned()));
    let root = work.as_ref().and_then(|w| Some(w.parent()?.to_owned()));
    if let (Some(pid), Some(work), Some(root)) = (pid, work, root)
        && wait_for_exit(pid, 30_000)
    {
        let mut app = Command::new(root.join(&exe_name));
        if let Err(e) = swap(&root, &work, &exe_name) {
            crate::log_error(&format!("No se pudo actualizar la versión portátil: {e}"));
            app.arg(FAILED);
        }
        // La nueva o, si no se ha podido cambiar, la de antes.
        let _ = app.current_dir(&root).spawn();
    }
    true
}

/// ¿Se acaba de intentar actualizar esta copia sin conseguirlo?
pub fn just_failed() -> bool {
    std::env::args_os().nth(1).as_deref() == Some(OsStr::new(FAILED))
}

/// Cambia el programa y la carpeta `vlc` por los nuevos. No toca nada más de
/// la carpeta. Si algo falla, deja lo que había.
fn swap(root: &Path, work: &Path, exe_name: &OsString) -> io::Result<()> {
    let (new, old) = (work.join("new"), work.join("old"));
    fs::create_dir_all(&old)?;
    let moves = [
        (root.join(exe_name), old.join("Ondalia.exe")),
        (root.join("vlc"), old.join("vlc")),
        (new.join("vlc"), root.join("vlc")),
        // Lo último: mientras siga ahí, `remove_leftover` sabe que el cambio
        // está a medias. Windows deja mover un .exe en marcha (este).
        (new.join("Ondalia.exe"), root.join(exe_name)),
    ];
    for (i, (from, to)) in moves.iter().enumerate() {
        if let Err(e) = rename(from, to) {
            for (from, to) in moves[..i].iter().rev() {
                let _ = rename(to, from);
            }
            return Err(e);
        }
    }
    Ok(())
}

/// Mueve insistiendo unos segundos: el antivirus o lo que quede por cerrarse
/// de la app pueden tener el archivo ocupado un momento.
fn rename(from: &Path, to: &Path) -> io::Result<()> {
    /// `ERROR_SHARING_VIOLATION`
    const IN_USE: i32 = 32;
    let start = Instant::now();
    loop {
        match fs::rename(from, to) {
            Err(e)
                if (e.kind() == io::ErrorKind::PermissionDenied
                    || e.raw_os_error() == Some(IN_USE))
                    && start.elapsed() < Duration::from_secs(10) =>
            {
                std::thread::sleep(Duration::from_millis(200));
            }
            result => return result,
        }
    }
}

/// Espera como mucho `ms` a que se cierre el proceso `pid`. `false` si sigue.
#[cfg(windows)]
fn wait_for_exit(pid: u32, ms: u32) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
    };

    // SAFETY: el identificador se comprueba antes de usarlo y se cierra.
    unsafe {
        let process = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if process.is_null() {
            return true; // Ya se ha cerrado.
        }
        let result = WaitForSingleObject(process, ms);
        CloseHandle(process);
        result == WAIT_OBJECT_0
    }
}

#[cfg(not(windows))]
fn wait_for_exit(_: u32, _: u32) -> bool {
    false
}

/// Carpetas de `dir` que dejó una Ondalia que ya no está abierta.
fn leftovers(dir: &Path, prefix: &str) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| {
            let name = e.file_name();
            name.to_str()
                .and_then(|n| n.strip_prefix(prefix)?.split('-').next()?.parse().ok())
                .is_some_and(|pid| pid == std::process::id() || wait_for_exit(pid, 0))
        })
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect()
}

/// Borra una carpeta de [`leftovers`]. `false` si aún la usa la versión nueva
/// que está haciendo el cambio: ahí está la única copia de lo que mueve.
fn remove_leftover(work: &Path) -> bool {
    let finisher = work.join("new").join("Ondalia.exe");
    // Windows no deja borrar un .exe en marcha.
    if finisher.exists() && fs::remove_file(&finisher).is_err() {
        return false;
    }
    fs::remove_dir_all(work).is_ok() || !work.exists()
}

/// Borra lo que haya quedado de una actualización anterior.
pub fn clean_up() {
    let mut leftovers = leftovers(&std::env::temp_dir(), TEMP_PREFIX);
    if let Some(dir) = app_dir() {
        leftovers.extend(self::leftovers(&dir, WORK_PREFIX));
    }
    if leftovers.is_empty() {
        return;
    }
    std::thread::spawn(move || {
        // El instalador, o la versión nueva que ha hecho el cambio, pueden
        // tardar un poco en cerrarse.
        for _ in 0..20 {
            leftovers.retain(|p| !remove_leftover(p));
            if leftovers.is_empty() {
                return;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    });
}

fn download_failed() -> String {
    tr!(
        "No se pudo descargar la versión nueva. Revisa tu conexión y prueba otra vez.",
        "Couldn't download the new version. Check your connection and try again."
    )
}

fn not_trusted() -> String {
    tr!(
        "Lo descargado no lleva la firma de Ondalia, así que no se ha instalado.",
        "The download isn't signed by Ondalia, so it wasn't installed."
    )
}

fn cannot_write() -> String {
    tr!(
        "No se pudo escribir en la carpeta de Ondalia. Descarga la versión nueva desde la web.",
        "Couldn't write to Ondalia's folder. Download the new version from the website."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // Clave y firma de prueba, hechas con `tauri signer`. No firman ninguna
    // versión publicada.
    const TEST_KEY: &str = include_str!("../tests/update-test.pub");
    const TEST_JSON: &[u8] = include_bytes!("../tests/update-test.json");
    const TEST_SIG: &[u8] = include_bytes!("../tests/update-test.json.sig");

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("prueba-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(path: PathBuf, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    #[test]
    fn accepts_only_what_the_key_signed() {
        let m = verify(TEST_JSON, TEST_SIG, TEST_KEY).expect("firma buena");
        assert_eq!(m.version, "9.9.9");
        assert_eq!(m.files[SETUP].size, 5);

        let tampered = String::from_utf8_lossy(TEST_JSON).replace("9.9.9", "9.9.8");
        assert!(verify(tampered.as_bytes(), TEST_SIG, TEST_KEY).is_none());
        assert!(verify(TEST_JSON, b"", TEST_KEY).is_none());
        assert!(verify(TEST_JSON, TEST_SIG, "basura").is_none());
        // La clave de verdad no acepta lo firmado con la de prueba.
        assert!(verify(TEST_JSON, TEST_SIG, PUBLIC_KEY).is_none());
    }

    /// Lo ejecuta el flujo de publicación con lo que acaba de firmar: si el
    /// secreto de GitHub no es la pareja de `update.pub`, no se publica.
    #[test]
    #[ignore = "necesita ONDALIA_MANIFEST"]
    fn the_release_manifest_is_valid() {
        let path = PathBuf::from(std::env::var("ONDALIA_MANIFEST").expect("ONDALIA_MANIFEST"));
        let dir = path.parent().unwrap();
        let json = fs::read(&path).unwrap();
        let sig = fs::read(dir.join(SIGNATURE)).unwrap();
        let m = verify(&json, &sig, PUBLIC_KEY).expect("la firma no corresponde a update.pub");
        assert_eq!(m.version, env!("CARGO_PKG_VERSION"));
        for name in [SETUP, PORTABLE] {
            let bytes = fs::read(dir.join(name)).unwrap();
            let hash: String = Sha256::digest(&bytes)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            assert_eq!(m.files[name].size, bytes.len() as u64, "{name}");
            assert!(m.files[name].sha256.eq_ignore_ascii_case(&hash), "{name}");
        }
    }

    #[test]
    fn tells_installed_from_portable() {
        let dir = temp("tipo");
        assert_eq!(kind(&dir), None);
        write(dir.join("vlc/libvlc.dll"), "");
        assert_eq!(kind(&dir), Some(Kind::Portable));
        write(dir.join("uninstall.exe"), "");
        assert_eq!(kind(&dir), Some(Kind::Installed));
        fs::remove_dir_all(dir).unwrap();
    }

    fn portable(dir: &Path) {
        write(dir.join("Mi Ondalia.exe"), "vieja");
        write(dir.join("vlc/libvlc.dll"), "vieja");
        write(dir.join("vlc/sobra.dll"), "vieja");
        write(dir.join("notas.txt"), "mías");
        write(dir.join("trabajo/new/Ondalia.exe"), "nueva");
    }

    #[test]
    #[cfg(windows)]
    fn leaves_other_running_copies_alone() {
        let dir = temp("restos");
        // Otra Ondalia abierta, que está descargando.
        let mut other = Command::new("ping")
            .args(["-n", "30", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let theirs = dir.join(format!("{WORK_PREFIX}{}-0", other.id()));
        write(theirs.join("descarga.zip"), "");
        write(dir.join(".ondalia-update-mia/notas.txt"), "");
        assert!(leftovers(&dir, WORK_PREFIX).is_empty());
        other.kill().unwrap();
        other.wait().unwrap();
        assert_eq!(leftovers(&dir, WORK_PREFIX), std::slice::from_ref(&theirs));

        // Se ha cerrado, pero la nueva está cambiando los archivos.
        let new = theirs.join("new/Ondalia.exe");
        fs::create_dir_all(new.parent().unwrap()).unwrap();
        fs::copy(r"C:\Windows\System32\PING.EXE", &new).unwrap();
        write(theirs.join("old/Ondalia.exe"), "la única copia");
        let mut finisher = Command::new(&new)
            .args(["-n", "30", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        assert!(!remove_leftover(&theirs));
        assert!(theirs.join("old/Ondalia.exe").exists());
        finisher.kill().unwrap();
        finisher.wait().unwrap();
        assert!(remove_leftover(&theirs));
        assert!(!theirs.exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn swaps_only_the_program_and_vlc() {
        let dir = temp("cambio");
        portable(&dir);
        write(dir.join("trabajo/new/vlc/libvlc.dll"), "nueva");
        swap(&dir, &dir.join("trabajo"), &"Mi Ondalia.exe".into()).unwrap();
        let read = |p: &str| fs::read_to_string(dir.join(p)).unwrap();
        // Conserva el nombre que le haya puesto la persona.
        assert_eq!(read("Mi Ondalia.exe"), "nueva");
        assert_eq!(read("vlc/libvlc.dll"), "nueva");
        assert!(!dir.join("vlc/sobra.dll").exists());
        assert_eq!(read("notas.txt"), "mías");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn puts_everything_back_if_something_fails() {
        let dir = temp("marcha-atras");
        portable(&dir); // Falta la carpeta `vlc` nueva.
        swap(&dir, &dir.join("trabajo"), &"Mi Ondalia.exe".into()).unwrap_err();
        let read = |p: &str| fs::read_to_string(dir.join(p)).unwrap();
        assert_eq!(read("Mi Ondalia.exe"), "vieja");
        assert_eq!(read("vlc/libvlc.dll"), "vieja");
        assert_eq!(read("vlc/sobra.dll"), "vieja");
        fs::remove_dir_all(dir).unwrap();
    }
}
