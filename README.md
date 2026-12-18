# iptv-rs

Reproductor IPTV de escritorio escrito en Rust, con interfaz nativa ([egui](https://github.com/emilk/egui)) y soporte para **listas M3U/M3U8** y **cuentas Xtream Codes**.

![Captura en tema oscuro](docs/captura-dark.png)

| Películas y series | Tema claro |
| --- | --- |
| ![Cuadrícula de pósters](docs/captura-peliculas.png) | ![Captura en tema claro](docs/captura-light.png) |

## Funciones

- **Fuentes M3U**: por URL o archivo local. Lee los atributos `tvg-id`, `tvg-name`, `tvg-logo` y `group-title`, además de `#EXTGRP`, `#EXTVLCOPT` (User-Agent y Referer) y las cabeceras estilo Kodi (`url|User-Agent=...`).
- **Xtream Codes**: inicio de sesión, TV en directo, películas y series, con sus categorías, episodios por temporada y guía corta (EPG). Muestra el programa actual y una barra de progreso.
- Varias fuentes guardadas, para cambiar de una a otra al momento.
- Búsqueda instantánea sin distinguir tildes ni mayúsculas ("espana" encuentra "España"), con `Ctrl+F`.
- Favoritos por fuente.
- Logos de los canales con carga diferida y caché limitada. Si un canal no tiene logo, se muestran sus iniciales.
- Lista de canales numerada y cuadrícula de pósters para películas y series.
- Navegación con teclado: `↑`/`↓` para moverse (y `←`/`→` en la cuadrícula), `Enter` para reproducir y `Esc` para borrar la búsqueda.
- Tema oscuro y tema claro. El sistema visual está descrito en [`docs/DESIGN.md`](docs/DESIGN.md).
- Las listas grandes (decenas de miles de canales) se manejan con fluidez: la lista solo dibuja las filas visibles.

### Reproductor integrado

Los canales y las películas se ven dentro de la propia ventana, con el motor de VLC 3 (64 bits). Hay tres tamaños:

- **En el panel**: el canal se ve en la pantalla de la derecha mientras sigues navegando por la lista.
- **En grande**: ocupa la ventana. Es el tamaño con el que se abren las películas y los episodios.
- **Pantalla completa**: con `F` o doble clic sobre el vídeo.

| Tecla | Acción |
| --- | --- |
| `Espacio` | Pausa / reanudar |
| `F` | Pantalla completa |
| `M` | Silenciar |
| `Esc` | Salir de pantalla completa o volver al panel |
| `↑` / `↓` (en grande) | Canal anterior / siguiente; en películas, volumen |
| `←` / `→` (en grande) | Retroceder / avanzar 10 s en películas |

Si un canal no se puede ver, la app lo dice en el propio reproductor y comprueba el enlace para explicar el motivo: servidor caído, usuario o contraseña rechazados, enlace que no existe, suscripción caducada… Desde ahí se puede reintentar o abrirlo en mpv o VLC.

La app usa el VLC instalado. También vale una carpeta `vlc` con VLC portátil junto al ejecutable. Si no hay VLC, o si en Ajustes eliges mpv o VLC, los canales se abren en una ventana aparte.

## Descargar

En [Releases](../../releases) está el ejecutable de Windows (`iptv-rs-vX.Y.Z-windows-x64.exe`). No necesita instalación: se descarga y se abre. Para reproducir hace falta tener [VLC](https://www.videolan.org/vlc/) de 64 bits (para el reproductor integrado) o [mpv](https://mpv.io).

## Compilar

Requisitos:

- [Rust](https://rustup.rs) estable (edición 2024).
- En Windows, Visual Studio Build Tools con la carga de trabajo «Desarrollo para el escritorio con C++» (incluye `rc.exe`, que incrusta el icono en el `.exe`).

```powershell
cargo build --release
```

El ejecutable queda en `target/release/iptv-rs.exe`, con su icono y los datos de versión. Es un único archivo: se puede copiar a cualquier carpeta.

### Publicar una versión

Al subir una etiqueta `vX.Y.Z`, el flujo [`release.yml`](.github/workflows/release.yml) pasa los tests, compila el ejecutable y lo publica en una nueva versión de GitHub:

```powershell
git tag v0.1.0
git push origin v0.1.0
```

## Uso

1. Pulsa **Añadir fuente**.
2. Elige **Lista M3U** (URL o archivo) o **Xtream Codes** (servidor, usuario y contraseña). Si pegas en «Servidor» el enlace `get.php?username=...&password=...` completo, se rellenan solos el usuario y la contraseña.
3. Navega por las pestañas (TV en directo, Películas, Series) y por las categorías. Para reproducir, haz doble clic o pulsa `Enter`.

Para probar sin proveedor, abre la lista de ejemplo [`examples/demo.m3u`](examples/demo.m3u). Sus canales son ficticios y no reproducen nada.

### Si una fuente no carga

- El mensaje de error dice qué ha fallado: servidor no encontrado, acceso rechazado, enlace que abre una página web…
- Algunos proveedores solo aceptan ciertos programas. La app se identifica como VLC; puedes cambiarlo en **Ajustes → User-Agent**.
- Si el enlace funciona en otros dispositivos pero aquí dice que no encuentra el servidor, puede que tu operador lo bloquee.
- Los errores inesperados se guardan en `%APPDATA%\iptv-rs\data\errores.log`.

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
| `IPTV_VIEW=form\|settings\|movies\|series\|welcome` | Abre ese diálogo o esa pestaña (`welcome` arranca sin fuentes). |
| `IPTV_PLAY=mini\|large\|full` | Reproduce el canal seleccionado, sin sonido, en ese tamaño. Con `IPTV_SCREENSHOT`, la captura se hace cuando hay imagen o un error. |

En el modo de desarrollo no se guarda nada: ni la configuración ni la posición de la ventana.

### Estructura

| Archivo | Contenido |
| --- | --- |
| `src/m3u.rs` | Parser M3U extendido |
| `src/xtream.rs` | Cliente de la API Xtream Codes (`player_api.php`) |
| `src/model.rs` | Modelo común (`Item`, `Library`, categorías) |
| `src/player.rs` | Detección y lanzamiento de mpv / VLC en otra ventana |
| `src/vlc.rs` | Carga de libVLC en tiempo de ejecución y recepción de los fotogramas |
| `src/playback.rs` | Reproductor integrado: estados, errores y controles |
| `src/net.rs` | Cliente HTTP (ureq) |
| `src/app.rs` | Pantallas y estado de la aplicación |
| `src/widgets.rs` | Componentes propios (botones, pestañas, buscador...) |
| `src/theme.rs` | Paleta, tipografía y estilo de egui |
| `src/icons.rs` | Iconos vectoriales de la interfaz |
| `src/icon.rs` | Icono del programa (ventana y `.exe`) |
| `build.rs` | Incrusta el icono y la versión en el `.exe` de Windows |
| `src/dev.rs` | Modo de capturas para desarrollo |

## Privacidad

La configuración (fuentes, credenciales de Xtream y favoritos) se guarda **en texto plano** en la carpeta de datos de la aplicación del sistema operativo. Las URLs de los streams de Xtream contienen el usuario y la contraseña, porque así funciona ese protocolo.

## Próximos pasos

- Elegir pista de audio y subtítulos en el reproductor integrado.
- Guía XMLTV completa para listas M3U (`url-tvg`).
- Catch-up / timeshift en Xtream.
- Guardado de credenciales en el almacén seguro del sistema.
- Caché local de las listas para arrancar sin conexión.
