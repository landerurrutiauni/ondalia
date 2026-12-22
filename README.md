<p align="center">
  <img src="docs/logo.png" width="112" alt="Logo de Ondalia">
</p>

<h1 align="center">Ondalia</h1>

<p align="center">
  Un reproductor IPTV para Windows con tus canales, películas y series.<br>
  Funciona con listas <b>M3U</b> y cuentas <b>Xtream Codes</b>. En español y en inglés.
</p>

<p align="center">
  <a href="../../releases/latest/download/Ondalia-setup-windows-x64.exe"><b>Descargar Ondalia para Windows</b></a>
  &nbsp;·&nbsp;
  <a href="../../releases">Todas las versiones</a>
  &nbsp;·&nbsp;
  <a href="#english">English</a>
</p>

![Pantalla de inicio de Ondalia](docs/captura-inicio.jpg)

> Ondalia no incluye canales ni contenido. Necesitas una lista o una cuenta de tu proveedor de IPTV. Las capturas usan un catálogo inventado para la demostración.

## Empezar

### 1. Instala Ondalia

Descarga el instalador, [`Ondalia-setup-windows-x64.exe`](../../releases/latest/download/Ondalia-setup-windows-x64.exe), y ábrelo. Se instala solo para tu usuario, sin pedir permisos de administrador, y aparece en el menú Inicio. Trae todo lo necesario para reproducir, así que no hace falta instalar nada más. Para quitarla: **Configuración de Windows → Aplicaciones → Ondalia → Desinstalar**.

¿Prefieres no instalar nada? Descarga la versión portátil, [`Ondalia-portable-windows-x64.zip`](../../releases/latest/download/Ondalia-portable-windows-x64.zip), descomprímela donde quieras y abre `Ondalia.exe` dentro de la carpeta **Ondalia**. Para quitarla, borra la carpeta.

La primera vez, Windows puede mostrar el aviso **«Windows protegió su PC»**. Sale con los programas que no tienen una firma digital de pago, como este. Pulsa **Más información** y después **Ejecutar de todas formas**. No vuelve a salir.

### 2. Añade tu lista

![Pantalla de bienvenida](docs/captura-bienvenida.jpg)

- **Lista M3U**: pega el enlace que te ha dado tu proveedor, o elige el archivo `.m3u` si lo tienes descargado.
- **Cuenta Xtream Codes**: escribe el servidor, el usuario y la contraseña. Si tu proveedor te dio un enlace que contiene `get.php?username=...&password=...`, pégalo entero en «Servidor» y el usuario y la contraseña se rellenan solos.

En unos segundos aparecen tus canales, películas y series.

## Qué puedes hacer

### Explorar como en una plataforma

Arriba tienes **Inicio**, **TV en directo**, **Películas**, **Series** y **Mi lista**. Cada categoría de tu lista es una fila que puedes recorrer con las flechas. Pulsa sobre una portada para ver su ficha, o el botón **+** para guardarla en **Mi lista**.

![Filas de películas y canales](docs/captura-catalogo.jpg)

### Seguir viendo

Si dejas una película o un episodio a medias, aparece en **Seguir viendo**, la primera fila de **Inicio**, con lo que te queda. Al abrirlo sigue donde lo dejaste; en la ficha también tienes **Desde el principio**. En las series, la ficha marca los episodios vistos y el botón principal te lleva al que toca. La **X** de una tarjeta la quita de la fila.

### Ver la tele

En **TV en directo**, un clic en un canal lo pone en el panel de la derecha, con lo que están echando ahora y lo siguiente (si tu proveedor da la guía). Doble clic, o **Ver en grande**, lo abre a toda ventana. Con las flechas te mueves por la lista e **Intro** lo abre.

La tecla **Retroceso** te devuelve al canal que veías antes, y la categoría **Recientes** guarda los últimos que has visto.

Si tu proveedor da la guía, la pestaña **Guía** la enseña en parrilla: un canal por fila y las próximas horas en horizontal. Pulsa un programa para ver de qué trata, o lo que echan ahora para ponerlo.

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

En las películas y series que traen subtítulos o varios idiomas, el botón de **audio y subtítulos** (abajo a la derecha) deja elegir el idioma y activar o quitar los subtítulos. Lo que elijas se mantiene en el siguiente episodio.

![Reproductor de Ondalia viendo una película](docs/captura-reproductor.jpg)

| Con el ratón | Con el teclado | Qué hace |
| --- | --- | --- |
| Clic en el vídeo | `Espacio` o `K` | Pausa o reanuda |
| Doble clic en el vídeo | `F` | Pantalla completa |
| Botones ↺10 y ↻10 | `←` / `→` | Retrocede o avanza 10 segundos (películas y series) |
| — | `↑` / `↓` | Sube o baja el volumen |
| Botón del altavoz | `M` | Silencia |
| Botón de audio y subtítulos | `C` | Elige idioma y subtítulos; `C` los quita o los vuelve a poner |
| Botones de canal (en directo) | `RePág` / `AvPág` | Canal anterior o siguiente |
| Botón ↶ (en directo) | `Retroceso` | Vuelve al último canal que viste |
| Flecha de arriba a la izquierda | `Esc` | Sale de pantalla completa, o vuelve atrás |

### Ocultar categorías

En **Ajustes → Categorías y control parental** eliges qué categorías se ven. Lo que ocultes no sale en Inicio, en las búsquedas ni en las listas. Con un **PIN** (de 4 a 8 números) nadie puede volver a mostrarlo sin saberlo.

### Versiones nuevas

Al abrirse, la app pregunta a GitHub cuál es la última versión publicada y te avisa si hay una más nueva (en el menú de tu lista). No envía nada tuyo. Puedes desactivarlo en **Ajustes → Acerca de**.

### Español o inglés

La app se abre en el idioma de tu Windows. Puedes cambiarlo cuando quieras en **Ajustes → Idioma** (menú de tu lista, arriba a la derecha).

## Si algo no funciona

**Un canal no se ve.** El reproductor te dice por qué. Prueba con **Reintentar**. Si es una cuenta Xtream y no se ve ningún canal en directo, abre el menú de tu lista → **Editar esta lista** y cambia el formato del vídeo a **HLS** (o al revés).

**La lista no carga.** El mensaje explica qué ha pasado. Si el enlace funciona en otros dispositivos pero aquí no, cambia en **Ajustes → Conexión** el nombre con el que se presenta la app (User-Agent): algunos proveedores solo aceptan ciertos programas.

**Dice que falta el motor de vídeo.** Vuelve a instalar Ondalia. En la versión portátil, comprueba que la carpeta `vlc` sigue junto a `Ondalia.exe`.

**Va lento con listas muy grandes.** Desactiva **Ajustes → Imágenes → Mostrar logos y carátulas**: la app deja de descargar las portadas.

**¿Dónde se guardan mis listas?** Solo en tu ordenador, en `%APPDATA%\iptv-rs\data`, junto con lo que has visto (para **Seguir viendo**). Las contraseñas de Xtream y los enlaces de las listas M3U se guardan cifrados con tu cuenta de Windows: si copias la carpeta a otro ordenador, tendrás que volver a escribirlos. Si la app se cierra por un error, ahí queda también un archivo `errores.log` que ayuda a encontrar el fallo.

**¿Cómo se actualiza?** Cuando hay una versión nueva, Ondalia avisa al abrirse. Pulsa el aviso del menú de tu lista y luego **Actualizar**: se descarga, se instala y se vuelve a abrir, con tus listas y ajustes como estaban. Funciona igual con el instalador y con la versión portátil. Antes de instalar nada comprueba que lleva la firma del proyecto. Las versiones anteriores a la 0.7.0 solo avisan: descarga la nueva una vez a mano y las siguientes ya se ponen solas.

**¿Hay versión para Mac o Linux?** De momento solo se publica el ejecutable de Windows. En otros sistemas se puede compilar desde el código (ver abajo), aunque el reproductor integrado solo está probado en Windows.

---

<h2 id="english">English</h2>

Ondalia is an IPTV player for Windows that brings your channels, movies and series together and looks and feels like a streaming platform. It works with **M3U** playlists and **Xtream Codes** accounts, and it is available in English and Spanish. It doesn't include any channels or content: you need a playlist or an account from your IPTV provider.

![Ondalia home screen in English](docs/captura-english.jpg)

### Getting started

1. **Download the installer, [`Ondalia-setup-windows-x64.exe`](../../releases/latest/download/Ondalia-setup-windows-x64.exe)**, and open it. It installs for your user only, without administrator rights, and adds Ondalia to the Start menu. It brings everything it needs to play video, so there's nothing else to install. Uninstall it from **Windows Settings → Apps**. If you'd rather not install anything, download the portable version, [`Ondalia-portable-windows-x64.zip`](../../releases/latest/download/Ondalia-portable-windows-x64.zip), unzip it anywhere and open `Ondalia.exe` in the **Ondalia** folder; delete the folder to remove it. If Windows shows **"Windows protected your PC"**, click **More info** and then **Run anyway**. This happens with apps that don't have a paid code-signing certificate, and only the first time.
2. **Add your list**: paste your M3U link (or pick the `.m3u` file), or enter your Xtream server, username and password. A `get.php?username=...&password=...` link pasted into "Server" fills in the rest.

The app starts in your Windows language. Change it at any time in **Settings → Language**.

### Using it

- Browse **Home**, **Live TV**, **Movies**, **Series** and **My List**. Click a cover for its details, or **+** to save it to My List.
- **Continue watching**, the first row on **Home**, keeps the movies and episodes you left halfway; they pick up where you stopped. A title's page has **Start over**, and a series' page marks the episodes you've seen.
- In **Live TV**, a click plays the channel in the side panel with what's on now and next. Double-click, or **Watch big**, to fill the window. `Backspace` goes back to the channel you were watching, and **Recent** lists the last ones you watched. If your provider has a guide, the **Guide** tab shows it as a grid.
- **Settings → Categories and parental control** hides the categories you choose from everywhere in the app. A PIN keeps anyone else from showing them again.
- When the app opens, it asks GitHub for the latest release and tells you if there's a newer one (in your list menu). Nothing of yours is sent. You can turn it off in **Settings → About**.
- In **Movies** and **Series**, **Filters** narrows by genre, decade, minimum rating or an actor or director, and sorts by recently added, newest, top rated or A to Z. Click an actor's name on a title's page to see everything they're in. With Xtream accounts, movie casts only come one movie at a time: **Check them all** downloads them once and keeps them.
- Press `/` or the magnifier to search. Accents don't matter.
- Movies and series with subtitles or several languages show an **audio and subtitles** button in the player to pick the language and turn subtitles on or off. Your choice carries over to the next episode.
- If a channel fails, the player tells you why and lets you **Try again** or open it in another player.

| Mouse | Keyboard | Action |
| --- | --- | --- |
| Click the video | `Space` or `K` | Pause or resume |
| Double-click the video | `F` | Full screen |
| ↺10 and ↻10 buttons | `←` / `→` | Back or forward 10 seconds (movies and series) |
| — | `↑` / `↓` | Volume up or down |
| Speaker button | `M` | Mute |
| Audio and subtitles button | `C` | Pick language and subtitles; `C` turns subtitles off or back on |
| Channel buttons (live) | `Page Up` / `Page Down` | Previous or next channel |
| ↶ button (live) | `Backspace` | Back to the last channel you watched |
| Top-left arrow | `Esc` | Leave full screen, or go back |

### Troubleshooting

- **A channel won't play**: try **Try again**. For Xtream accounts where no live channel plays, edit the list and switch the video format between **MPEG-TS** and **HLS**.
- **The list won't load**: read the message. If the link works elsewhere, change the User-Agent in **Settings → Connection**.
- **Updating**: Ondalia tells you when a new version is out. Open your list's menu, choose the new version and select **Update**: it downloads, checks the project's signature, installs and opens again. Versions before 0.7.0 only notify you, so download the new one by hand once.
- **"The video engine is missing"**: reinstall Ondalia. In the portable version, check that the `vlc` folder is still next to `Ondalia.exe`.
- **Your data** stays on your computer, in `%APPDATA%\iptv-rs\data`. Xtream passwords and M3U links are encrypted with your Windows account, so if you copy that folder to another computer you'll have to enter them again.

---

<h2 id="privacidad">Privacidad / Privacy</h2>

Ondalia no tiene cuentas, anuncios ni estadísticas de uso. Solo se conecta a:

- Los servidores de las listas y cuentas que añades tú, y a las direcciones de logos, carátulas y guía de programación que vienen en ellas.
- GitHub, al abrirse, para saber si hay una versión nueva. La petición solo lleva la versión de la app, y se puede desactivar en **Ajustes → Acerca de**. Si pulsas **Actualizar**, también la descarga de ahí.

Tus listas, contraseñas e historial se quedan en tu ordenador. El vídeo lo reproduce el motor de VLC que va dentro de Ondalia, sin conectarse a ningún otro sitio.

Ondalia has no accounts, ads or usage analytics. It only connects to the servers of the playlists and accounts you add (and to the logo, artwork and TV guide addresses they contain), and to GitHub when it starts, to check for a new version: that request only carries the app's version and can be turned off in **Settings → About**. If you select **Update**, the new version is downloaded from there too. Your lists, passwords and history stay on your computer. Apart from that, this program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.

<h2 id="code-signing-policy">Code signing policy</h2>

Los ejecutables de cada versión se compilan en GitHub Actions a partir de este repositorio, con el flujo [`release.yml`](.github/workflows/release.yml), y se publican en [Versiones](../../releases).

Every release is built from this repository by GitHub Actions ([`release.yml`](.github/workflows/release.yml)) and published on the [Releases](../../releases) page.

- Committers and reviewers: [landerurrutiauni](https://github.com/landerurrutiauni)
- Approvers: [landerurrutiauni](https://github.com/landerurrutiauni)
- Privacy policy: see [Privacidad / Privacy](#privacidad)

---

## Para desarrolladores / For developers

Ondalia es una app [Tauri 2](https://tauri.app): la interfaz está hecha con [Svelte 5](https://svelte.dev) y TypeScript, y todo lo demás (listas M3U, API de Xtream, ajustes y reproducción) en Rust. El vídeo lo pinta libVLC (VLC 3), que va con la app y se carga en tiempo de ejecución, en una ventana nativa que queda debajo de la interfaz web. El sistema visual está descrito en [`docs/DESIGN.md`](docs/DESIGN.md).

### Requisitos

- [Rust](https://rustup.rs) estable (edición 2024).
- [Node.js](https://nodejs.org) 22 o posterior.
- En Windows, Visual Studio Build Tools con «Desarrollo para el escritorio con C++». WebView2 ya viene con Windows 10 y 11.

### Compilar y probar

```powershell
npm install
npm run tauri dev
```

`npm run tauri dev` arranca la interfaz con recarga en caliente y abre la app. Antes, la primera vez, descarga VLC de videolan.org y deja en `src-tauri/vlc` el motor que va con la app (`npm run vlc`, ver [`scripts/vlc.mjs`](scripts/vlc.mjs)); `tauri build` hace lo mismo. Para el ejecutable final:

```powershell
npx tauri build --no-bundle
```

Queda en `src-tauri/target/release/ondalia.exe`, con la interfaz dentro, y a su lado la carpeta `vlc` con el motor de vídeo. Con `npx tauri build` se crea además el instalador, en `src-tauri/target/release/bundle/nsis/`.

Comprobaciones (las mismas que pasa el flujo de CI):

```powershell
npm run check
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

### Publicar una versión

Al subir una etiqueta `vX.Y.Z`, el flujo [`release.yml`](.github/workflows/release.yml) pasa los tests, compila la app y publica una nueva versión de GitHub con el instalador (`Ondalia-setup-windows-x64.exe`) y la versión portátil (`Ondalia-portable-windows-x64.zip`), los dos con el motor de VLC dentro. También publica `update.json` y su firma, con los que Ondalia se actualiza sola. Los nombres no cambian entre versiones, así que los enlaces de descarga de este README siempre llevan a la última.

El mismo flujo puede firmar los ejecutables con SignPath y mandar cada versión a winget. Las dos cosas están desactivadas hasta configurarlas: los pasos están en [`docs/PUBLICAR.md`](docs/PUBLICAR.md).

### Modo de desarrollo

Con estas variables de entorno se revisa la interfaz sin intervención manual. Mientras alguna está activa no se guarda nada: ni la configuración ni la posición de la ventana.

| Variable | Efecto |
| --- | --- |
| `IPTV_DEMO=<lista>` | Arranca con esa lista (ruta o URL de un M3U). Un enlace `.../get.php?username=...&password=...` se abre como cuenta Xtream. [`examples/demo.m3u`](examples/demo.m3u) tiene canales ficticios que no reproducen nada. |
| `IPTV_VIEW=<pantalla>` | Abre `home`, `live`, `movies`, `series`, `mylist`, `search`, `settings`, `form`, `detail` o `welcome` (esta última arranca sin listas). |
| `IPTV_PLAY=mini\|large\|full` | Reproduce, sin sonido, el primer elemento de la pantalla en ese tamaño. |
| `IPTV_SEEK=<segundos>` | Con `IPTV_PLAY`, salta a ese segundo. |
| `IPTV_LANG=es\|en` | Fuerza el idioma. |
| `IPTV_UPDATE_URL=<url>` | Comprueba las versiones nuevas en esa dirección en vez de en GitHub (en modo de desarrollo no se comprueba si no). |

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
| `scripts/vlc.mjs`, `src-tauri/vlc/` | Descarga de VLC y selección de los módulos que van con la app |
| `src-tauri/src/settings.rs` | Ajustes en `settings.json`, con importación de los de versiones anteriores |
| `src-tauri/src/secret.rs` | Cifrado de contraseñas y enlaces con la protección de datos de Windows (DPAPI) |
| `src-tauri/src/history.rs` | Lo visto (`historial.json`): por dónde va cada película o episodio y los últimos canales |
| `src-tauri/src/update.rs` | Aviso de versión nueva (pregunta a GitHub por la última publicada) y apertura de enlaces del proyecto |
| `src-tauri/src/self_update.rs` | Descarga, comprobación de la firma y cambio por la versión nueva |
| `src-tauri/src/i18n.rs` | Mensajes del backend en los dos idiomas |
| `src-tauri/src/dev.rs` | Modo de desarrollo |
| `docs/make_logo.py` | Genera el logo |

## Créditos

- Las capturas del reproductor y de TV en directo muestran [Big Buck Bunny](https://peach.blender.org), © Blender Foundation, con licencia [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/). El resto de títulos, portadas y canales de las capturas son inventados.
- Iconos de [Lucide](https://lucide.dev) (licencia ISC) y tipografía [Figtree](https://github.com/erikdkennedy/figtree) (licencia SIL OFL).
- La reproducción usa [libVLC](https://www.videolan.org/vlc/libvlc.html), de VideoLAN, que va sin modificar dentro de Ondalia (licencia LGPL 2.1 o posterior; algunos módulos, GPL 2 o posterior). VLC es una marca de VideoLAN; Ondalia no tiene relación con VideoLAN.
- Las licencias de todas las bibliotecas que lleva la app están en [`docs/LICENCIAS-TERCEROS.md`](docs/LICENCIAS-TERCEROS.md).

## Aviso legal / Legal notice

Ondalia es solo un reproductor: no incluye, vende ni enlaza canales, películas ni series, y no tiene relación con ningún proveedor de IPTV. Úsalo solo con listas y cuentas que tengas derecho a ver; lo que reproduzcas es responsabilidad tuya y de tu proveedor. VLC es una marca de VideoLAN, y Ondalia no tiene relación con VideoLAN.

Ondalia is only a player: it doesn't include, sell or link to any channels, movies or series, and it isn't affiliated with any IPTV provider. Only use it with playlists and accounts you have the right to watch; what you play is your and your provider's responsibility. VLC is a trademark of VideoLAN, and Ondalia isn't affiliated with VideoLAN.

## Licencia / License

Ondalia es software libre con licencia [MIT](LICENSE): puedes usarlo, copiarlo, modificarlo y compartirlo gratis, también en otros proyectos, siempre que conserves el aviso de copyright. Se ofrece tal cual, sin garantías.

Ondalia is free software under the [MIT license](LICENSE): you can use, copy, modify and share it for free, including in other projects, as long as you keep the copyright notice. It comes as is, without warranty.
