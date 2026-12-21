//! Motor de vídeo integrado: libVLC 3 cargada en tiempo de ejecución.
//!
//! No se enlaza con VLC al compilar. Al reproducir se carga `libvlc` de la
//! carpeta `vlc` que va junto al programa (la prepara `scripts/vlc.mjs` y la
//! incluyen el instalador y la versión portátil) o, si falta, de un VLC
//! instalado en el sistema. Si no hay ninguna, la aplicación sigue
//! funcionando con un reproductor externo.
//!
//! VLC decodifica y dibuja el vídeo directamente en una ventana nativa que
//! está debajo de la interfaz web (ver `video.rs`), así que no hay que copiar
//! fotogramas: se ve con la misma calidad y el mismo consumo que en VLC.

use std::ffi::{CStr, CString, c_char, c_int, c_uint, c_void};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::tr;

type Instance = c_void;
type Media = c_void;

/// `libvlc_track_description_t`: lista enlazada de pistas de audio o
/// subtítulos.
#[repr(C)]
struct TrackDescription {
    id: c_int,
    name: *mut c_char,
    next: *mut TrackDescription,
}

/// Una pista de audio o de subtítulos tal como la nombra VLC
/// («Pista 1 - [Español]»).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Track {
    pub id: i32,
    pub name: String,
}
type MediaPlayer = c_void;

/// Funciones de libVLC 3 que se usan.
struct Api {
    new: unsafe extern "C" fn(c_int, *const *const c_char) -> *mut Instance,
    get_version: unsafe extern "C" fn() -> *const c_char,
    media_new_location: unsafe extern "C" fn(*mut Instance, *const c_char) -> *mut Media,
    media_add_option: unsafe extern "C" fn(*mut Media, *const c_char),
    media_release: unsafe extern "C" fn(*mut Media),
    player_new_from_media: unsafe extern "C" fn(*mut Media) -> *mut MediaPlayer,
    player_release: unsafe extern "C" fn(*mut MediaPlayer),
    player_play: unsafe extern "C" fn(*mut MediaPlayer) -> c_int,
    player_stop: unsafe extern "C" fn(*mut MediaPlayer),
    player_set_pause: unsafe extern "C" fn(*mut MediaPlayer, c_int),
    player_get_state: unsafe extern "C" fn(*mut MediaPlayer) -> c_int,
    player_get_time: unsafe extern "C" fn(*mut MediaPlayer) -> i64,
    player_get_length: unsafe extern "C" fn(*mut MediaPlayer) -> i64,
    player_set_time: unsafe extern "C" fn(*mut MediaPlayer, i64),
    player_is_seekable: unsafe extern "C" fn(*mut MediaPlayer) -> c_int,
    player_has_vout: unsafe extern "C" fn(*mut MediaPlayer) -> c_uint,
    player_set_hwnd: unsafe extern "C" fn(*mut MediaPlayer, *mut c_void),
    video_set_mouse_input: unsafe extern "C" fn(*mut MediaPlayer, c_uint),
    video_set_key_input: unsafe extern "C" fn(*mut MediaPlayer, c_uint),
    audio_set_volume: unsafe extern "C" fn(*mut MediaPlayer, c_int) -> c_int,
    audio_set_mute: unsafe extern "C" fn(*mut MediaPlayer, c_int),
    video_get_spu_description: unsafe extern "C" fn(*mut MediaPlayer) -> *mut TrackDescription,
    video_get_spu: unsafe extern "C" fn(*mut MediaPlayer) -> c_int,
    video_set_spu: unsafe extern "C" fn(*mut MediaPlayer, c_int) -> c_int,
    audio_get_track_description: unsafe extern "C" fn(*mut MediaPlayer) -> *mut TrackDescription,
    audio_get_track: unsafe extern "C" fn(*mut MediaPlayer) -> c_int,
    audio_set_track: unsafe extern "C" fn(*mut MediaPlayer, c_int) -> c_int,
    track_description_list_release: unsafe extern "C" fn(*mut TrackDescription),
}

/// libVLC cargada y una instancia lista para crear reproductores.
pub struct Engine {
    api: Api,
    instance: *mut Instance,
    pub version: String,
    // Mantiene la DLL cargada mientras vivan los punteros de `api`.
    _lib: libloading::Library,
}

// libVLC es segura entre hilos para las llamadas que se hacen aquí, y la
// instancia vive hasta que termina el programa.
unsafe impl Send for Engine {}
unsafe impl Sync for Engine {}

static ENGINE: OnceLock<Result<Engine, String>> = OnceLock::new();

/// Carga libVLC la primera vez (y recuerda el resultado, bueno o malo).
pub fn engine(vlc_exe: Option<&Path>) -> Result<&'static Engine, &'static str> {
    ENGINE
        .get_or_init(|| Engine::load(&candidate_dirs(vlc_exe)))
        .as_ref()
        .map_err(String::as_str)
}

/// Dónde buscar libVLC: primero el motor que va con Ondalia (la carpeta `vlc`
/// junto al ejecutable, que prepara `npm run vlc`) y, si no está, el de un VLC
/// instalado en el ordenador.
fn candidate_dirs(vlc_exe: Option<&Path>) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(Path::to_path_buf))
    {
        dirs.push(dir.join("vlc"));
    }
    if let Some(dir) = vlc_exe.and_then(Path::parent) {
        dirs.push(dir.to_path_buf());
    }
    dirs
}

/// Si a la carpeta de VLC le falta la caché de módulos (`plugins/plugins.dat`).
///
/// La versión portátil se publica sin ella: al descomprimir un .zip, la fecha
/// de cada archivo cambia según la zona horaria del ordenador, y VLC no usa la
/// caché si las fechas no coinciden con las que anotó. Así que la crea VLC al
/// arrancar la primera vez, con las fechas de este ordenador: tarda unas
/// décimas de segundo una vez y desde entonces arranca en unos 35 ms. Si la
/// carpeta no se puede escribir, lo vuelve a intentar en cada arranque.
fn missing_plugin_cache(dir: &Path) -> bool {
    let plugins = dir.join("plugins");
    plugins.is_dir() && !plugins.join("plugins.dat").exists()
}

fn library_name() -> &'static str {
    if cfg!(windows) {
        "libvlc.dll"
    } else if cfg!(target_os = "macos") {
        "libvlc.dylib"
    } else {
        "libvlc.so.5"
    }
}

unsafe fn open_library(path: &Path) -> Result<libloading::Library, libloading::Error> {
    #[cfg(windows)]
    {
        // Así libvlccore.dll se busca junto a libvlc.dll y no en el PATH.
        use libloading::os::windows;
        unsafe { windows::Library::load_with_flags(path, windows::LOAD_WITH_ALTERED_SEARCH_PATH) }
            .map(Into::into)
    }
    #[cfg(not(windows))]
    {
        unsafe { libloading::Library::new(path) }
    }
}

/// Busca una función en la DLL. `T` es el tipo del puntero a función.
unsafe fn symbol<T: Copy>(lib: &libloading::Library, name: &str) -> Result<T, String> {
    let mut c_name = name.as_bytes().to_vec();
    c_name.push(0);
    unsafe { lib.get::<T>(&c_name) }.map(|s| *s).map_err(|e| {
        tr!(
            "La versión de VLC no es compatible ({name}): {e}",
            "This VLC version isn't compatible ({name}): {e}"
        )
    })
}

impl Engine {
    fn load(dirs: &[PathBuf]) -> Result<Engine, String> {
        let mut last_err = None;
        for dir in dirs {
            let path = dir.join(library_name());
            if !path.is_file() {
                continue;
            }
            match unsafe { open_library(&path) } {
                Ok(lib) => return unsafe { Self::init(lib, missing_plugin_cache(dir)) },
                Err(e) => last_err = Some(format!("{}: {e}", path.display())),
            }
        }
        Err(match last_err {
            Some(e) => tr!(
                "No se pudo cargar el motor de vídeo ({e}). Vuelve a instalar Ondalia.",
                "Couldn't load the video engine ({e}). Reinstall Ondalia."
            ),
            None => tr!(
                "Falta el motor de vídeo: no está la carpeta «vlc» junto a Ondalia. Vuelve a \
                 instalar Ondalia.",
                "The video engine is missing: there's no “vlc” folder next to Ondalia. \
                 Reinstall Ondalia."
            ),
        })
    }

    unsafe fn init(lib: libloading::Library, rebuild_cache: bool) -> Result<Engine, String> {
        macro_rules! sym {
            ($name:literal) => {
                unsafe { symbol(&lib, $name) }?
            };
        }
        let api = Api {
            new: sym!("libvlc_new"),
            get_version: sym!("libvlc_get_version"),
            media_new_location: sym!("libvlc_media_new_location"),
            media_add_option: sym!("libvlc_media_add_option"),
            media_release: sym!("libvlc_media_release"),
            player_new_from_media: sym!("libvlc_media_player_new_from_media"),
            player_release: sym!("libvlc_media_player_release"),
            player_play: sym!("libvlc_media_player_play"),
            player_stop: sym!("libvlc_media_player_stop"),
            player_set_pause: sym!("libvlc_media_player_set_pause"),
            player_get_state: sym!("libvlc_media_player_get_state"),
            player_get_time: sym!("libvlc_media_player_get_time"),
            player_get_length: sym!("libvlc_media_player_get_length"),
            player_set_time: sym!("libvlc_media_player_set_time"),
            player_is_seekable: sym!("libvlc_media_player_is_seekable"),
            player_has_vout: sym!("libvlc_media_player_has_vout"),
            player_set_hwnd: sym!("libvlc_media_player_set_hwnd"),
            video_set_mouse_input: sym!("libvlc_video_set_mouse_input"),
            video_set_key_input: sym!("libvlc_video_set_key_input"),
            audio_set_volume: sym!("libvlc_audio_set_volume"),
            audio_set_mute: sym!("libvlc_audio_set_mute"),
            video_get_spu_description: sym!("libvlc_video_get_spu_description"),
            video_get_spu: sym!("libvlc_video_get_spu"),
            video_set_spu: sym!("libvlc_video_set_spu"),
            audio_get_track_description: sym!("libvlc_audio_get_track_description"),
            audio_get_track: sym!("libvlc_audio_get_track"),
            audio_set_track: sym!("libvlc_audio_set_track"),
            track_description_list_release: sym!("libvlc_track_description_list_release"),
        };

        let version = unsafe { CStr::from_ptr((api.get_version)()) }
            .to_string_lossy()
            .into_owned();
        if !version.starts_with("3.") {
            return Err(tr!(
                "El reproductor integrado necesita VLC 3 y está instalado VLC {version}.",
                "The built-in player needs VLC 3, but VLC {version} is installed."
            ));
        }

        let mut args = vec![
            "--quiet",
            "--no-video-title-show",
            "--no-osd",
            "--no-snapshot-preview",
            "--no-sub-autodetect-file",
            "--http-reconnect",
            "--network-caching=1500",
        ];
        if rebuild_cache {
            // Examina todos los módulos y guarda la caché en plugins.dat.
            args.push("--reset-plugins-cache");
        }
        let args: Vec<CString> = args
            .iter()
            .map(|a| CString::new(*a).expect("argumento sin NUL"))
            .collect();
        let argv: Vec<*const c_char> = args.iter().map(|a| a.as_ptr()).collect();
        let instance = unsafe { (api.new)(argv.len() as c_int, argv.as_ptr()) };
        if instance.is_null() {
            return Err(tr!(
                "El motor de vídeo no arrancó (¿falta la carpeta «plugins»?). Vuelve a instalar \
                 Ondalia.",
                "The video engine didn't start (is the “plugins” folder missing?). Reinstall \
                 Ondalia."
            ));
        }
        Ok(Engine {
            api,
            instance,
            version,
            _lib: lib,
        })
    }

    /// Empieza a reproducir `url` dibujando en la ventana `hwnd`.
    pub fn play(
        &'static self,
        url: &str,
        options: &[String],
        hwnd: *mut c_void,
    ) -> Result<Player, String> {
        let c_url = CString::new(url)
            .map_err(|_| tr!("URL de stream no válida.", "Invalid stream URL."))?;
        let api = &self.api;
        unsafe {
            let media = (api.media_new_location)(self.instance, c_url.as_ptr());
            if media.is_null() {
                return Err(tr!(
                    "VLC no acepta esta URL.",
                    "VLC doesn't accept this URL."
                ));
            }
            for opt in options {
                if let Ok(c) = CString::new(opt.as_str()) {
                    (api.media_add_option)(media, c.as_ptr());
                }
            }
            let mp = (api.player_new_from_media)(media);
            (api.media_release)(media);
            if mp.is_null() {
                return Err(tr!(
                    "VLC no pudo crear el reproductor.",
                    "VLC couldn't create the player."
                ));
            }
            // Los clics y las teclas son para la interfaz, no para VLC.
            (api.video_set_mouse_input)(mp, 0);
            (api.video_set_key_input)(mp, 0);
            if !hwnd.is_null() {
                (api.player_set_hwnd)(mp, hwnd);
            }
            let player = Player { engine: self, mp };
            if (api.player_play)(mp) != 0 {
                return Err(tr!(
                    "VLC no pudo empezar la reproducción.",
                    "VLC couldn't start playback."
                ));
            }
            Ok(player)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Opening,
    Buffering,
    Playing,
    Paused,
    Stopped,
    Ended,
    Error,
}

/// Un reproductor de VLC. Al soltarlo se para y se libera.
pub struct Player {
    engine: &'static Engine,
    mp: *mut MediaPlayer,
}

// El puntero solo se usa con llamadas de libVLC, que son seguras entre hilos.
unsafe impl Send for Player {}

impl Player {
    fn api(&self) -> &Api {
        &self.engine.api
    }

    pub fn state(&self) -> State {
        match unsafe { (self.api().player_get_state)(self.mp) } {
            0 | 1 => State::Opening,
            2 => State::Buffering,
            3 => State::Playing,
            4 => State::Paused,
            5 => State::Stopped,
            6 => State::Ended,
            _ => State::Error,
        }
    }

    /// Ya hay vídeo en pantalla.
    pub fn has_video(&self) -> bool {
        unsafe { (self.api().player_has_vout)(self.mp) > 0 }
    }

    pub fn set_pause(&self, pause: bool) {
        unsafe { (self.api().player_set_pause)(self.mp, c_int::from(pause)) }
    }

    /// Posición y duración en milisegundos (0 si no se conocen).
    pub fn time(&self) -> (i64, i64) {
        unsafe {
            let t = (self.api().player_get_time)(self.mp).max(0);
            let len = (self.api().player_get_length)(self.mp).max(0);
            (t, len)
        }
    }

    pub fn seekable(&self) -> bool {
        unsafe { (self.api().player_is_seekable)(self.mp) != 0 }
    }

    pub fn seek(&self, ms: i64) {
        unsafe { (self.api().player_set_time)(self.mp, ms.max(0)) }
    }

    /// Copia y libera una lista de pistas de VLC. Se salta la entrada
    /// «Desactivar» (id -1): la interfaz pone la suya.
    fn read_tracks(&self, list: *mut TrackDescription) -> Vec<Track> {
        let mut out = Vec::new();
        let mut node = list;
        while !node.is_null() {
            let d = unsafe { &*node };
            if d.id >= 0 {
                let name = if d.name.is_null() {
                    String::new()
                } else {
                    unsafe { CStr::from_ptr(d.name) }
                        .to_string_lossy()
                        .into_owned()
                };
                out.push(Track { id: d.id, name });
            }
            node = d.next;
        }
        if !list.is_null() {
            unsafe { (self.api().track_description_list_release)(list) };
        }
        out
    }

    /// Pistas de subtítulos y la elegida (-1 si están desactivados).
    pub fn subtitles(&self) -> (Vec<Track>, i32) {
        let list = unsafe { (self.api().video_get_spu_description)(self.mp) };
        let tracks = self.read_tracks(list);
        let current = unsafe { (self.api().video_get_spu)(self.mp) };
        (tracks, current)
    }

    /// Elige una pista de subtítulos; -1 los quita.
    pub fn set_subtitle(&self, id: i32) {
        unsafe { (self.api().video_set_spu)(self.mp, id) };
    }

    /// Pistas de audio (idiomas) y la que suena.
    pub fn audio_tracks(&self) -> (Vec<Track>, i32) {
        let list = unsafe { (self.api().audio_get_track_description)(self.mp) };
        let tracks = self.read_tracks(list);
        let current = unsafe { (self.api().audio_get_track)(self.mp) };
        (tracks, current)
    }

    pub fn set_audio_track(&self, id: i32) {
        unsafe { (self.api().audio_set_track)(self.mp, id) };
    }

    pub fn set_volume(&self, volume: u8, muted: bool) {
        unsafe {
            (self.api().audio_set_volume)(self.mp, c_int::from(volume.min(100)));
            (self.api().audio_set_mute)(self.mp, c_int::from(muted));
        }
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        unsafe {
            (self.api().player_stop)(self.mp);
            (self.api().player_release)(self.mp);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::missing_plugin_cache;
    use std::fs;

    #[test]
    fn rebuilds_the_plugin_cache_only_when_it_is_missing() {
        let dir = std::env::temp_dir().join(format!("ondalia-vlc-cache-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        // Sin carpeta plugins no es un VLC: no hay nada que rehacer.
        assert!(!missing_plugin_cache(&dir));
        fs::create_dir(dir.join("plugins")).unwrap();
        assert!(missing_plugin_cache(&dir));
        fs::write(dir.join("plugins").join("plugins.dat"), b"cache").unwrap();
        assert!(!missing_plugin_cache(&dir));
        fs::remove_dir_all(&dir).unwrap();
    }
}
