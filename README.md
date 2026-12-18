<p align="center">
  <img src="docs/logo.png" width="112" alt="Logo de Nova IPTV">
</p>

<h1 align="center">Nova IPTV</h1>

<p align="center">
  Tus canales, películas y series en una app de escritorio para Windows.<br>
  Funciona con listas <b>M3U</b> y cuentas <b>Xtream Codes</b>. En español y en inglés.
</p>

<p align="center">
  <a href="../../releases/latest/download/Nova-IPTV-windows-x64.exe"><b>Descargar Nova IPTV para Windows</b></a>
  &nbsp;·&nbsp;
  <a href="../../releases">Todas las versiones</a>
  &nbsp;·&nbsp;
  <a href="#english">English</a>
</p>

![Pantalla de inicio de Nova IPTV](docs/captura-inicio.jpg)

> Nova IPTV no incluye canales ni contenido. Necesitas una lista o una cuenta de tu proveedor de IPTV. Las capturas usan un catálogo inventado para la demostración.

## Empezar

### 1. Instala VLC

Nova IPTV reproduce el vídeo con el motor de [VLC](https://www.videolan.org/vlc/). Instálalo una vez, en su versión de **64 bits** (la que ofrece la web por defecto), y ya está: no hace falta abrirlo nunca.

### 2. Descarga Nova IPTV y ábrela

Descarga [`Nova-IPTV-windows-x64.exe`](../../releases/latest/download/Nova-IPTV-windows-x64.exe) y haz doble clic. No se instala: es un único archivo que puedes guardar donde quieras, por ejemplo en el escritorio.

La primera vez, Windows puede mostrar el aviso **«Windows protegió su PC»**. Sale con los programas que no tienen una firma digital de pago, como este. Pulsa **Más información** y después **Ejecutar de todas formas**. No vuelve a salir.

### 3. Añade tu lista

![Pantalla de bienvenida](docs/captura-bienvenida.jpg)

- **Lista M3U**: pega el enlace que te ha dado tu proveedor, o elige el archivo `.m3u` si lo tienes descargado.
- **Cuenta Xtream Codes**: escribe el servidor, el usuario y la contraseña. Si tu proveedor te dio un enlace que contiene `get.php?username=...&password=...`, pégalo entero en «Servidor» y el usuario y la contraseña se rellenan solos.

En unos segundos aparecen tus canales, películas y series.

## Qué puedes hacer

### Explorar como en una plataforma

Arriba tienes **Inicio**, **TV en directo**, **Películas**, **Series** y **Mi lista**. Cada categoría de tu lista es una fila que puedes recorrer con las flechas. Pulsa sobre una portada para ver su ficha, o el botón **+** para guardarla en **Mi lista**.

![Filas de películas y canales](docs/captura-catalogo.jpg)

### Ver la tele

En **TV en directo**, un clic en un canal lo pone en el panel de la derecha, con lo que están echando ahora y lo siguiente (si tu proveedor da la guía). Doble clic, o **Ver en grande**, lo abre a toda ventana. Con las flechas te mueves por la lista e **Intro** lo abre.

![TV en directo con la guía de programación](docs/captura-tv.jpg)

### Series por temporadas

La ficha de una serie muestra sus temporadas y episodios. Al acabar un episodio, el reproductor te ofrece el siguiente.

![Ficha de una serie con sus episodios](docs/captura-ficha.jpg)

### Filtrar y ordenar

En **Películas** y **Series**, el botón **Filtros** deja quedarte con un género, una década, una valoración mínima o un actor o director, y ordenar por lo añadido hace poco, lo más nuevo, lo mejor valorado o de la A a la Z. Solo aparece lo que trae tu lista. En la ficha de un título, pulsa el nombre de un actor para ver todo lo suyo.

Con una cuenta Xtream, el reparto de las películas solo viene en la ficha de cada una. La primera vez, **Revisar todas** lo descarga en segundo plano; queda guardado y después solo se piden las películas nuevas.

### Buscar

Pulsa la lupa o la tecla `/` y escribe. No hace falta poner tildes: «espana» encuentra «España».

### El reproductor

El vídeo se ve dentro de la app. Si un canal no funciona, te lo dice ahí mismo (caído, enlace inexistente, suscripción caducada…) y te deja **reintentar** o abrirlo en otro reproductor.

![Reproductor de Nova IPTV viendo una película](docs/captura-reproductor.jpg)

| Con el ratón | Con el teclado | Qué hace |
| --- | --- | --- |
| Clic en el vídeo | `Espacio` o `K` | Pausa o reanuda |
| Doble clic en el vídeo | `F` | Pantalla completa |
| Botones ↺10 y ↻10 | `←` / `→` | Retrocede o avanza 10 segundos (películas y series) |
| — | `↑` / `↓` | Sube o baja el volumen |
| Botón del altavoz | `M` | Silencia |
| Botones de canal (en directo) | `RePág` / `AvPág` | Canal anterior o siguiente |
| Flecha de arriba a la izquierda | `Esc` | Sale de pantalla completa, o vuelve atrás |

### Español o inglés

La app se abre en el idioma de tu Windows. Puedes cambiarlo cuando quieras en **Ajustes → Idioma** (menú de tu lista, arriba a la derecha).

## Si algo no funciona

**Un canal no se ve.** El reproductor te dice por qué. Prueba con **Reintentar**. Si es una cuenta Xtream y no se ve ningún canal en directo, abre el menú de tu lista → **Editar esta lista** y cambia el formato del vídeo a **HLS** (o al revés).

**La lista no carga.** El mensaje explica qué ha pasado. Si el enlace funciona en otros dispositivos pero aquí no, cambia en **Ajustes → Conexión** el nombre con el que se presenta la app (User-Agent): algunos proveedores solo aceptan ciertos programas.

**Dice que no encuentra VLC.** Instala VLC de **64 bits** en la carpeta que propone su instalador (paso 1) y pulsa **Ajustes → Reproductor → Buscar otra vez**, o vuelve a abrir la app.

**Va lento con listas muy grandes.** Desactiva **Ajustes → Imágenes → Mostrar logos y carátulas**: la app deja de descargar las portadas.

**¿Dónde se guardan mis listas?** Solo en tu ordenador, en `%APPDATA%\iptv-rs\data`. Las contraseñas de Xtream se guardan sin cifrar, así que no compartas esa carpeta. Si la app se cierra por un error, ahí queda también un archivo `errores.log` que ayuda a encontrar el fallo.

**¿Hay versión para Mac o Linux?** De momento solo se publica el ejecutable de Windows. En otros sistemas se puede compilar desde el código (ver abajo), aunque el reproductor integrado solo está probado en Windows.

---

<h2 id="english">English</h2>

Nova IPTV brings your channels, movies and series together in a Windows desktop app that looks and feels like a streaming platform. It works with **M3U** playlists and **Xtream Codes** accounts, and it is available in English and Spanish. It doesn't include any channels or content: you need a playlist or an account from your IPTV provider.

![Nova IPTV home screen in English](docs/captura-english.jpg)

### Getting started

1. **Install [VLC](https://www.videolan.org/vlc/)**, the 64-bit version (the website's default). Nova IPTV uses its engine to play video; you never need to open VLC itself.
2. **Download [`Nova-IPTV-windows-x64.exe`](../../releases/latest/download/Nova-IPTV-windows-x64.exe)** and double-click it. There's nothing to install. If Windows shows **"Windows protected your PC"**, click **More info** and then **Run anyway**. This happens with apps that don't have a paid code-signing certificate, and only the first time.
3. **Add your list**: paste your M3U link (or pick the `.m3u` file), or enter your Xtream server, username and password. A `get.php?username=...&password=...` link pasted into "Server" fills in the rest.

The app starts in your Windows language. Change it at any time in **Settings → Language**.

### Using it

- Browse **Home**, **Live TV**, **Movies**, **Series** and **My List**. Click a cover for its details, or **+** to save it to My List.
- In **Live TV**, a click plays the channel in the side panel with what's on now and next. Double-click, or **Watch big**, to fill the window.
- In **Movies** and **Series**, **Filters** narrows by genre, decade, minimum rating or an actor or director, and sorts by recently added, newest, top rated or A to Z. Click an actor's name on a title's page to see everything they're in. With Xtream accounts, movie casts only come one movie at a time: **Check them all** downloads them once and keeps them.
- Press `/` or the magnifier to search. Accents don't matter.
- If a channel fails, the player tells you why and lets you **Try again** or open it in another player.

| Mouse | Keyboard | Action |
| --- | --- | --- |
| Click the video | `Space` or `K` | Pause or resume |
| Double-click the video | `F` | Full screen |
| ↺10 and ↻10 buttons | `←` / `→` | Back or forward 10 seconds (movies and series) |
| — | `↑` / `↓` | Volume up or down |
| Speaker button | `M` | Mute |
| Channel buttons (live) | `Page Up` / `Page Down` | Previous or next channel |
| Top-left arrow | `Esc` | Leave full screen, or go back |

### Troubleshooting

- **A channel won't play**: try **Try again**. For Xtream accounts where no live channel plays, edit the list and switch the video format between **MPEG-TS** and **HLS**.
- **The list won't load**: read the message. If the link works elsewhere, change the User-Agent in **Settings → Connection**.
- **VLC not found**: install 64-bit VLC in the folder its installer suggests, then press **Settings → Player → Search again**, or restart the app.
- **Your data** stays on your computer, in `%APPDATA%\iptv-rs\data`. Xtream passwords are stored unencrypted, so don't share that folder.

---

## Para desarrolladores / For developers

Nova IPTV es una app [Tauri 2](https://tauri.app): la interfaz está hecha con [Svelte 5](https://svelte.dev) y TypeScript, y todo lo demás (listas M3U, API de Xtream, ajustes y reproducción) en Rust. El vídeo lo pinta libVLC (VLC 3), cargado en tiempo de ejecución, en una ventana nativa que queda debajo de la interfaz web. El sistema visual está descrito en [`docs/DESIGN.md`](docs/DESIGN.md).

### Requisitos

- [Rust](https://rustup.rs) estable (edición 2024).
- [Node.js](https://nodejs.org) 22 o posterior.
- En Windows, Visual Studio Build Tools con «Desarrollo para el escritorio con C++». WebView2 ya viene con Windows 10 y 11.
- VLC de 64 bits, para probar el reproductor.

### Compilar y probar

```powershell
npm install
npm run tauri dev
```

`npm run tauri dev` arranca la interfaz con recarga en caliente y abre la app. Para el ejecutable final:

```powershell
npx tauri build --no-bundle
```

Queda en `src-tauri/target/release/nova-iptv.exe`, con la interfaz dentro: es un único archivo.

Comprobaciones (las mismas que pasa el flujo de CI):

```powershell
npm run check
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

### Publicar una versión

Al subir una etiqueta `vX.Y.Z`, el flujo [`release.yml`](.github/workflows/release.yml) pasa los tests, compila el ejecutable y lo publica como `Nova-IPTV-windows-x64.exe` en una nueva versión de GitHub. El nombre no cambia entre versiones, así que el enlace de descarga de este README siempre lleva a la última.

### Modo de desarrollo

Con estas variables de entorno se revisa la interfaz sin intervención manual. Mientras alguna está activa no se guarda nada: ni la configuración ni la posición de la ventana.

| Variable | Efecto |
| --- | --- |
| `IPTV_DEMO=<lista>` | Arranca con esa lista (ruta o URL de un M3U). Un enlace `.../get.php?username=...&password=...` se abre como cuenta Xtream. [`examples/demo.m3u`](examples/demo.m3u) tiene canales ficticios que no reproducen nada. |
| `IPTV_VIEW=<pantalla>` | Abre `home`, `live`, `movies`, `series`, `mylist`, `search`, `settings`, `form`, `detail` o `welcome` (esta última arranca sin listas). |
| `IPTV_PLAY=mini\|large\|full` | Reproduce, sin sonido, el primer elemento de la pantalla en ese tamaño. |
| `IPTV_SEEK=<segundos>` | Con `IPTV_PLAY`, salta a ese segundo. |
| `IPTV_LANG=es\|en` | Fuerza el idioma. |

### Estructura

| Ruta | Contenido |
| --- | --- |
| `src/App.svelte`, `src/pages/` | Pantallas: inicio, TV en directo, películas, series, Mi lista, búsqueda |
| `src/components/` | Cartel principal, filas, portadas, fichas, formularios, ajustes |
| `src/player/` | Controles del reproductor y estados (conectando, error, fin) |
| `src/lib/` | Llamadas a Rust (`api.ts`), estado de la app (`store.svelte.ts`) y textos en los dos idiomas (`i18n.svelte.ts`) |
| `src-tauri/src/commands.rs` | Órdenes que la interfaz pide a Rust |
| `src-tauri/src/library.rs` | Carga de una lista y envío a la interfaz (sin las URL, que llevan la contraseña) |
| `src-tauri/src/m3u.rs` | Parser M3U extendido (`tvg-*`, `group-title`, `#EXTVLCOPT`, cabeceras estilo Kodi) |
| `src-tauri/src/xtream.rs` | Cliente de la API Xtream Codes (`player_api.php`) |
| `src-tauri/src/vlc.rs`, `video.rs` | Carga de libVLC y ventana de vídeo bajo la interfaz |
| `src-tauri/src/playback.rs` | Reproductor integrado: estados, errores y controles |
| `src-tauri/src/player.rs` | Reproductor externo (mpv o VLC en su propia ventana) |
| `src-tauri/src/settings.rs` | Ajustes en `settings.json`, con importación de los de versiones anteriores |
| `src-tauri/src/i18n.rs` | Mensajes del backend en los dos idiomas |
| `src-tauri/src/dev.rs` | Modo de desarrollo |
| `docs/make_logo.py` | Genera el logo |

## Créditos

- La captura del reproductor muestra [Big Buck Bunny](https://peach.blender.org), © Blender Foundation, con licencia [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/). El resto de títulos, portadas y canales de las capturas son inventados.
- Iconos de [Lucide](https://lucide.dev) (licencia ISC) y tipografía [Figtree](https://github.com/erikdkennedy/figtree) (licencia SIL OFL).
- La reproducción usa [libVLC](https://www.videolan.org/vlc/libvlc.html) de la instalación de VLC del usuario; Nova IPTV no la incluye.
