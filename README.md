# iptv-rs

Reproductor IPTV de escritorio escrito en Rust, con interfaz nativa ([egui](https://github.com/emilk/egui)) y soporte para **listas M3U/M3U8** y **cuentas Xtream Codes**.

![Captura en tema oscuro](docs/captura-dark.png)

## Funciones

- **Fuentes M3U**: por URL o archivo local. Lee los atributos `tvg-id`, `tvg-name`, `tvg-logo` y `group-title`, además de `#EXTGRP`, `#EXTVLCOPT` (User-Agent y Referer) y las cabeceras estilo Kodi (`url|User-Agent=...`).
- **Xtream Codes**: inicio de sesión, TV en directo, películas y series, con sus categorías, episodios por temporada y guía corta (EPG). Muestra el programa actual y una barra de progreso.
- Varias fuentes guardadas, para cambiar de una a otra al momento.
- Búsqueda instantánea sin distinguir tildes ni mayúsculas ("espana" encuentra "España"), con `Ctrl+F`.
- Favoritos por fuente.
- Logos de los canales con carga diferida y caché limitada. Si un canal no tiene logo, se muestran sus iniciales.
- Navegación con teclado: `↑`/`↓` para moverse, `Enter` para reproducir y `Esc` para borrar la búsqueda.
- Tema oscuro y tema claro.
- Las listas grandes (decenas de miles de canales) se manejan con fluidez: la lista solo dibuja las filas visibles.

La reproducción se hace en **mpv** o **VLC**. La app detecta cuál está instalado; también se puede indicar otro reproductor en Ajustes.

## Requisitos

- [Rust](https://rustup.rs) estable (edición 2024).
- En Windows, Visual Studio Build Tools con la carga de trabajo «Desarrollo para el escritorio con C++».
- [mpv](https://mpv.io) o [VLC](https://www.videolan.org/vlc/) para reproducir.

## Compilar y ejecutar

```powershell
cargo run --release
```

El ejecutable queda en `target/release/iptv-rs.exe`.

## Uso

1. Pulsa **Añadir fuente**.
2. Elige **Lista M3U** (URL o archivo) o **Xtream Codes** (servidor, usuario y contraseña). Si pegas en «Servidor» el enlace `get.php?username=...&password=...` completo, se rellenan solos el usuario y la contraseña.
3. Navega por las pestañas (TV en directo, Películas, Series) y por las categorías. Para reproducir, haz doble clic o pulsa `Enter`.

Para probar sin proveedor, abre la lista de ejemplo [`examples/demo.m3u`](examples/demo.m3u). Sus canales son ficticios y no reproducen nada.

## Desarrollo

```powershell
cargo test
cargo clippy --all-targets
```

Hay un modo de desarrollo, controlado por variables de entorno, que sirve para revisar la interfaz sin intervención manual:

| Variable | Efecto |
| --- | --- |
| `IPTV_DEMO=<ruta.m3u>` | Arranca con esa lista y no guarda ninguna configuración. |
| `IPTV_SCREENSHOT=<salida.png>` | Guarda una captura de la ventana cuando la lista carga y cierra la app. |
| `IPTV_THEME=light` | Fuerza el tema claro. |
| `IPTV_VIEW=form\|settings\|movies\|series` | Abre ese diálogo o esa pestaña. |

### Estructura

| Archivo | Contenido |
| --- | --- |
| `src/m3u.rs` | Parser M3U extendido |
| `src/xtream.rs` | Cliente de la API Xtream Codes (`player_api.php`) |
| `src/model.rs` | Modelo común (`Item`, `Library`, categorías) |
| `src/player.rs` | Detección y lanzamiento de mpv / VLC |
| `src/net.rs` | Cliente HTTP (ureq) |
| `src/app.rs` | Interfaz y estado de la aplicación |
| `src/theme.rs` | Paleta, tipografía e icono |
| `src/dev.rs` | Modo de capturas para desarrollo |

## Privacidad

La configuración (fuentes, credenciales de Xtream y favoritos) se guarda **en texto plano** en la carpeta de datos de la aplicación del sistema operativo. Las URLs de los streams de Xtream contienen el usuario y la contraseña, porque así funciona ese protocolo.

## Próximos pasos

- Reproductor integrado en la ventana (libmpv).
- Guía XMLTV completa para listas M3U (`url-tvg`).
- Catch-up / timeshift en Xtream.
- Guardado de credenciales en el almacén seguro del sistema.
- Caché local de las listas para arrancar sin conexión.
