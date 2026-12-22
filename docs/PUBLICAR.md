# Publicar Ondalia

Cómo se publica una versión, cómo funciona la clave de las actualizaciones, cómo se activa la firma con SignPath y cómo se publica en winget. SignPath y winget están preparados en [`release.yml`](../.github/workflows/release.yml), pero no hacen nada hasta que se crean las variables de GitHub que se explican aquí.

Los tokens y claves van siempre en **GitHub → el repositorio → Settings → Secrets and variables → Actions**: nunca en el código ni pegados en un chat.

## 1. Publicar una versión

1. Cambia el número de versión en `package.json`, `package-lock.json` (dos sitios), `src-tauri/Cargo.toml` y `src-tauri/Cargo.lock`.
2. Haz el commit y crea la etiqueta con el mismo número: `git tag -a v0.5.2 -m v0.5.2`.
3. Sube las dos cosas: `git push origin main` y `git push origin v0.5.2`.

El flujo comprueba que la etiqueta coincide con `package.json`, pasa los tests, compila y publica la versión con estos archivos:

| Archivo | Qué es |
| --- | --- |
| `Ondalia-setup-windows-x64.exe` | El instalador: se instala para el usuario, sin permisos de administrador, con acceso en el menú Inicio y desinstalador. |
| `Ondalia-portable-windows-x64.zip` | La versión portátil, para quien no quiera instalar nada: una carpeta con `Ondalia.exe` y la carpeta `vlc`. |
| `update.json` y `update.json.sig` | La versión y la huella de los dos archivos anteriores, y su firma. Los usa Ondalia para actualizarse sola; nadie tiene que descargarlos. |

El instalador y la versión portátil llevan dentro el motor de VLC: `tauri build` lo descarga de videolan.org y lo prepara con [`scripts/vlc.mjs`](../scripts/vlc.mjs). Para cambiar de versión de VLC, se cambian en ese archivo el número y la huella del .zip.

## 2. La clave de las actualizaciones

Desde la 0.7.0, Ondalia descarga e instala las versiones nuevas. Para que nadie pueda colar un programa falso, solo acepta lo que esté firmado con una clave que solo tiene el proyecto:

- **La privada** firma cada versión. Está en el **secreto** `UPDATE_SIGNING_KEY` de GitHub y en una copia guardada fuera de GitHub.
- **La pública** va dentro de la app, en [`src-tauri/update.pub`](../src-tauri/update.pub), y no es secreta.

No tiene que ver con SignPath: aquella firma es para Windows y esta, para que Ondalia se fíe de sus propias actualizaciones.

> **Si se pierde la clave privada, las copias ya instaladas no podrán actualizarse solas nunca más:** habría que poner una clave nueva y pedir a todo el mundo que descargue esa versión a mano. Guarda una copia en otro sitio, por ejemplo en una memoria USB. Los secretos de GitHub no se pueden volver a leer.

Se crea una sola vez, desde la carpeta del proyecto:

1. Crea la clave. Se guarda en la carpeta `ondalia-clave` de tu usuario:

   ```powershell
   npx.cmd tauri signer generate --ci -w "$HOME\ondalia-clave\ondalia.key"
   ```

2. Guarda la privada en GitHub como secreto, sin que se vea en pantalla:

   ```powershell
   Get-Content -Raw "$HOME\ondalia-clave\ondalia.key" | gh secret set UPDATE_SIGNING_KEY --repo landerurrutiauni/ondalia
   ```

3. Copia la pública en la app y haz el commit:

   ```powershell
   Copy-Item "$HOME\ondalia-clave\ondalia.key.pub" src-tauri\update.pub
   ```

4. Haz una copia de la carpeta `ondalia-clave` fuera del ordenador.

Al publicar, el flujo firma `update.json` y comprueba con `update.pub` que la firma es buena. Si falta el secreto o no es la pareja de esa clave pública, falla y no se publica nada.

Las versiones anteriores a la 0.7.0 no se actualizan solas: avisan y abren la página de descarga.

## 3. Firmar los ejecutables con SignPath

[SignPath Foundation](https://signpath.org) firma gratis los programas de código abierto. El certificado está a nombre de «SignPath Foundation», que es lo que Windows mostrará como editor. Con la firma, el aviso «Windows protegió su PC» suele desaparecer con el tiempo, a medida que los ejecutables firmados ganan reputación.

### Antes de pedirlo

- **Verificación en dos pasos** activada en GitHub (y luego también en SignPath). Es obligatoria.
- **Una versión publicada con el instalador.** SignPath pide que el proyecto ya esté publicado tal y como se va a firmar.
- **Lo que ya está hecho en el repositorio:** licencia MIT, la sección [Code signing policy](../README.md#code-signing-policy) con los responsables, la de [privacidad](../README.md#privacidad), las versiones compiladas en GitHub Actions y los datos que exigen en los ejecutables (nombre «Ondalia» y la misma versión en los dos archivos).

### Pedirlo

Rellena el formulario de [signpath.org/apply](https://signpath.org/apply) con:

- Repositorio: `https://github.com/landerurrutiauni/ondalia`
- Página de descarga: `https://github.com/landerurrutiauni/ondalia/releases`
- Sistema de compilación: GitHub Actions (`.github/workflows/release.yml`)
- Qué se firma: dos ejecutables de Windows, la app y su instalador NSIS.

Deciden ellos y no hay recurso: piden que el programa tenga algo de reputación (descargas, estrellas, tiempo publicado), así que con un proyecto nuevo pueden decir que no o pedir que esperes.

### Si te aceptan: configurarlo

En la web de SignPath:

1. Activa la verificación en dos pasos.
2. **Trusted Build Systems:** añade el predefinido **GitHub.com** a la organización y vincúlalo al proyecto. Instala la [SignPath GitHub App](https://github.com/apps/signpath) con acceso al repositorio `ondalia`.
3. **Proyecto:** con el *slug* `ondalia`. Si tiene otro, crea en GitHub la variable `SIGNPATH_PROJECT_SLUG` con ese valor.
4. **Artifact configuration** (la predeterminada del proyecto): pega esta. Firma los dos ejecutables y exige que se llamen «Ondalia» y lleven la versión de la etiqueta, como piden sus normas.

   ```xml
   <?xml version="1.0" encoding="utf-8"?>
   <artifact-configuration xmlns="http://signpath.io/artifact-configuration/v1">
     <parameters>
       <parameter name="version" required="true" />
     </parameters>
     <zip-file>
       <pe-file-set product-name="Ondalia" product-version="${version}">
         <include path="Ondalia-windows-x64.exe" />
         <include path="Ondalia-setup-windows-x64.exe" />
         <for-each>
           <authenticode-sign />
         </for-each>
       </pe-file-set>
     </zip-file>
   </artifact-configuration>
   ```

5. **Signing policy:** la de publicación, con el *slug* `release-signing` y tú como aprobador. Si tiene otro *slug*, crea la variable `SIGNPATH_POLICY_SLUG`.
6. **Token:** crea un token de API con permiso para enviar firmas (*submitter*) en esa política. En GitHub, guárdalo como **secreto** `SIGNPATH_API_TOKEN`.
7. En GitHub, crea la **variable** `SIGNPATH_ORGANIZATION_ID` con el identificador de tu organización de SignPath (está en su configuración). Desde ese momento, las versiones se firman.
8. Añade al README, en la sección «Code signing policy», la frase que exigen: «Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/)». Se puede hacer en el mismo cambio que la siguiente versión.

### En cada versión

Al subir la etiqueta, el flujo se para en **Firmar con SignPath** y espera a que apruebes la firma en la web de SignPath (te llega un aviso). Tienes una hora; si no, el paso falla, no se publica nada y basta con volver a lanzar el flujo. Antes de publicar, el flujo comprueba que los dos archivos estén bien firmados.

El instalador y el `Ondalia.exe` de la versión portátil salen firmados (los archivos de VLC ya vienen firmados por VideoLAN). El programa que el instalador copia en el ordenador no: SignPath no puede abrir un instalador NSIS para firmar lo que lleva dentro. Para eso haría falta firmar en dos tandas, con dos aprobaciones en cada versión.

## 4. Publicar en winget

Con winget, Ondalia se instala con `winget install Ondalia.Ondalia` y se actualiza con `winget upgrade`. winget usa el instalador, así que hace falta una versión publicada que lo tenga.

El identificador es `Ondalia.Ondalia` (editor y app), a juego con el editor que lleva el instalador desde la 0.5.3 (`publisher` en `src-tauri/tauri.conf.json`). Después del primer envío ya no se cambia fácilmente. También se puede instalar escribiendo solo `winget install ondalia`.

### La primera vez, a mano

1. Instala Komac, la herramienta que prepara y envía los manifiestos:

   ```powershell
   winget install komac
   ```

2. En GitHub, crea un token **clásico** (Settings → Developer settings → Personal access tokens → Tokens (classic)) con el permiso `public_repo`, y dáselo a Komac (te lo pide y lo guarda):

   ```powershell
   komac token add
   ```

3. Prepara los manifiestos de la versión publicada (cambia `0.5.3` por la que sea):

   ```powershell
   komac new Ondalia.Ondalia --version 0.5.3 --urls https://github.com/landerurrutiauni/ondalia/releases/download/v0.5.3/Ondalia-setup-windows-x64.exe --license MIT --license-url https://github.com/landerurrutiauni/ondalia/blob/main/LICENSE --package-url https://github.com/landerurrutiauni/ondalia --output manifests --exit
   ```

   Komac lee casi todo del instalador y pregunta lo que falte; la descripción corta, en inglés, puede ser «IPTV player for M3U playlists and Xtream Codes accounts». Con `--exit` guarda los manifiestos en `manifests` sin enviar nada todavía.

4. Pruébalo en tu ordenador. El primer comando necesita PowerShell como administrador; la carpeta es la que ha creado Komac dentro de `manifests`:

   ```powershell
   winget settings --enable LocalManifestFiles
   ```

   ```powershell
   winget validate --manifest <carpeta de la versión>
   ```

   ```powershell
   winget install --manifest <carpeta de la versión>
   ```

5. Envíalo. Komac abre una *pull request* en `microsoft/winget-pkgs` desde tu *fork* de ese repositorio. Si todavía no lo tienes y Komac falla con «Could not resolve to a Repository with the name '<usuario>/winget-pkgs'», créalo en <https://github.com/microsoft/winget-pkgs/fork> y repite el envío:

   ```powershell
   komac submit <carpeta de la versión>
   ```

La primera vez, un robot de Microsoft pide en la *pull request* que aceptes su acuerdo de contribución (CLA): contesta con un comentario que diga `@microsoft-github-policy-service agree`. Unos robots instalan y analizan la app, y luego la revisa una persona. Puede tardar unos días. Si te piden algo en la *pull request*, contesta en 5 días; si no, se cierra sola a los 8. Cuando la acepten, `winget install Ondalia.Ondalia` funciona en unas horas.

### Las siguientes versiones, solas

1. Haz un *fork* de [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) en tu cuenta.
2. Crea otro token **clásico** con los permisos `public_repo` y `workflow`, y guárdalo en GitHub como **secreto** `WINGET_TOKEN`.
3. Crea la **variable** `WINGET_IDENTIFIER` con el valor `Ondalia.Ondalia`.

Desde entonces, al publicar cada versión el trabajo **winget** del flujo abre la *pull request* con el nuevo instalador, usando [winget-releaser](https://github.com/vedantmgoyal9/winget-releaser). Parte de la versión anterior que hay en winget y copia sus datos. La 0.5.3 se envió con VLC como dependencia, porque aún no lo llevaba dentro: en la primera versión que se envíe después hay que quitarla a mano en su *pull request* (las líneas de `Dependencies:` del archivo `.installer.yaml`). Desde ahí, las siguientes ya salen sin ella. Mientras Microsoft no haya aceptado la primera versión, ese trabajo no tiene de dónde partir: lo comprueba y se salta el envío con un aviso, sin fallar.

El token caduca cuando le hayas dicho al crearlo y GitHub avisa por correo unos días antes. Para renovarlo, en Tokens (classic) pulsa **Regenerate token** y guarda el nuevo en el secreto `WINGET_TOKEN`.

Cuando esté aceptada, conviene añadir al README la forma de instalarla con winget.

## Resumen de variables y secretos

| Nombre | Tipo | Para qué |
| --- | --- | --- |
| `UPDATE_SIGNING_KEY` | Secreto (obligatorio) | Clave privada que firma las actualizaciones. |
| `SIGNPATH_ORGANIZATION_ID` | Variable | Activa la firma. |
| `SIGNPATH_API_TOKEN` | Secreto | Token de SignPath para enviar las firmas. |
| `SIGNPATH_PROJECT_SLUG` | Variable (opcional) | Si el proyecto de SignPath no se llama `ondalia`. |
| `SIGNPATH_POLICY_SLUG` | Variable (opcional) | Si la política no se llama `release-signing`. |
| `WINGET_IDENTIFIER` | Variable | Activa el envío a winget. |
| `WINGET_TOKEN` | Secreto | Token clásico para abrir las *pull requests* en winget. |
