// Prepara el motor de vídeo que va dentro de Ondalia: descarga VLC oficial
// (videolan.org), comprueba su huella y deja en src-tauri/vlc solo lo que
// hace falta para reproducir. `tauri build` y `tauri dev` lo ejecutan antes de
// compilar (beforeBuildCommand / beforeDevCommand); si ya está preparado, no
// hace nada.
//
// Uso: npm run vlc

import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, utimesSync, writeFileSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

// Para cambiar de versión: el número y la huella del .zip, que se publica
// junto a él (vlc-<versión>-win64.zip.sha256).
const VERSION = '3.0.24';
const SHA256 = 'fcf30850371ad10c9373cc4f0f4501e7dee49e3e9ae9f20c72fb2661a1ca6323';
const URL = `https://download.videolan.org/pub/videolan/vlc/${VERSION}/win64/vlc-${VERSION}-win64.zip`;

// De la raíz del zip, solo el motor y sus licencias.
const ROOT_FILES = ['libvlc.dll', 'libvlccore.dll', 'COPYING.txt', 'AUTHORS.txt', 'THANKS.txt', 'README.txt'];
// Traducciones de los textos de VLC que ve el usuario (como los nombres de las
// pistas de audio): las de los idiomas de Ondalia. El inglés va dentro.
const LOCALES = ['es'];
// Módulos (rutas dentro de plugins/) que no hacen falta para reproducir: la
// interfaz de VLC, emitir o grabar, codificadores, discos, capturadoras y
// sintonizadores, visualizaciones y servicios en línea.
const DROP = [
  'gui/',
  'lua/',
  'visualization/',
  'video_splitter/',
  'access_output/',
  'stream_out/',
  'mux/',
  'services_discovery/',
  'meta_engine/',
  'codec/libx264_plugin.dll',
  'codec/libx26410b_plugin.dll',
  'codec/libx265_plugin.dll',
  'codec/libqsv_plugin.dll',
  'codec/libtwolame_plugin.dll',
  'codec/libaom_plugin.dll',
  'codec/libfluidsynth_plugin.dll',
  'codec/libcrystalhd_plugin.dll',
  'access/libvnc_plugin.dll',
  'access/libdcp_plugin.dll',
  'access/liblibbluray_plugin.dll',
  'access/libbluray-',
  'access/libsftp_plugin.dll',
  'access/libcdda_plugin.dll',
  'access/libdshow_plugin.dll',
  'access/libdtv_plugin.dll',
  'access/libdvdnav_plugin.dll',
  'access/libdvdread_plugin.dll',
  'access/libvcd_plugin.dll',
  'access/libvdr_plugin.dll',
  'access/libscreen_plugin.dll',
  'access/libaccess_wasapi_plugin.dll',
  'access/libnfs_plugin.dll',
  'misc/libaudioscrobbler_plugin.dll',
  'misc/libfingerprinter_plugin.dll',
  'misc/libaddonsfsstorage_plugin.dll',
  'misc/libaddonsvorepository_plugin.dll',
  'misc/libexport_plugin.dll',
  'misc/libvod_rtsp_plugin.dll',
];
// Archivos de src-tauri/vlc que están en el repositorio y no se borran.
const COMMITTED = ['LEEME.txt', 'COPYING.LIB.txt'];

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const out = join(root, 'src-tauri', 'vlc');
const work = join(root, 'src-tauri', 'target', 'vlc');
const zip = join(work, `vlc-${VERSION}-win64.zip`);
// Si cambia la versión o la selección, se vuelve a preparar.
const recipe = JSON.stringify({ VERSION, SHA256, ROOT_FILES, LOCALES, DROP, fechas: 2 });
const stamp = join(work, 'preparado.json');

const sha256 = (file) => createHash('sha256').update(readFileSync(file)).digest('hex');

function walk(dir, base = dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? walk(join(dir, e.name), base) : [relative(base, join(dir, e.name)).replaceAll('\\', '/')],
  );
}

async function download() {
  if (existsSync(zip) && sha256(zip) === SHA256) return;
  console.log(`Descargando VLC ${VERSION} de videolan.org…`);
  const res = await fetch(URL);
  if (!res.ok) throw new Error(`No se pudo descargar ${URL}: ${res.status} ${res.statusText}`);
  const data = Buffer.from(await res.arrayBuffer());
  const got = createHash('sha256').update(data).digest('hex');
  if (got !== SHA256) throw new Error(`La huella de ${URL} no coincide: ${got}, se esperaba ${SHA256}`);
  writeFileSync(zip, data);
}

async function main() {
  if (process.platform !== 'win32') {
    console.log('El VLC incluido es solo para Windows: no se prepara en este sistema.');
    return;
  }
  if (existsSync(join(out, 'libvlc.dll')) && existsSync(stamp) && readFileSync(stamp, 'utf8') === recipe) {
    console.log(`VLC ${VERSION} ya está preparado en src-tauri/vlc.`);
    return;
  }

  mkdirSync(work, { recursive: true });
  await download();

  const tmp = join(work, 'zip');
  rmSync(tmp, { recursive: true, force: true });
  mkdirSync(tmp);
  // El tar de Windows (bsdtar) abre .zip.
  execFileSync(join(process.env.SystemRoot ?? 'C:\\Windows', 'System32', 'tar.exe'), ['-xf', zip, '-C', tmp]);
  const src = join(tmp, `vlc-${VERSION}`);

  mkdirSync(out, { recursive: true });
  for (const name of readdirSync(out)) {
    if (!COMMITTED.includes(name)) rmSync(join(out, name), { recursive: true, force: true });
  }

  // Se conservan las fechas de los archivos: la caché de módulos (plugins.dat)
  // las guarda y, si cambian, VLC vuelve a examinar esos módulos al arrancar.
  const copy = (rel) => cpSync(join(src, rel), join(out, rel), { recursive: true, preserveTimestamps: true });
  ROOT_FILES.forEach(copy);
  LOCALES.forEach((l) => copy(`locale/${l}`));
  const plugins = walk(join(src, 'plugins')).filter((rel) => !DROP.some((d) => rel.startsWith(d)));
  plugins.forEach((rel) => copy(`plugins/${rel}`));
  // El instalador (NSIS) y los .zip guardan las fechas en pasos de 2 segundos:
  // se redondean ya, para que coincidan con las que anota la caché.
  for (const rel of walk(out)) {
    const file = join(out, rel);
    const { atime, mtimeMs } = statSync(file);
    utimesSync(file, atime, new Date(Math.floor(mtimeMs / 2000) * 2000));
  }

  // Caché de módulos: sin ella, VLC examina cada módulo cada vez que arranca.
  execFileSync(join(src, 'vlc-cache-gen.exe'), [join(out, 'plugins')]);
  if (!existsSync(join(out, 'plugins', 'plugins.dat'))) throw new Error('vlc-cache-gen no creó plugins.dat');

  rmSync(tmp, { recursive: true, force: true });
  writeFileSync(stamp, recipe);
  const bytes = walk(out).reduce((n, rel) => n + statSync(join(out, rel)).size, 0);
  console.log(`VLC ${VERSION} preparado en src-tauri/vlc: ${plugins.length} módulos, ${(bytes / 2 ** 20).toFixed(0)} MB.`);
}

main().catch((e) => {
  console.error(e.message ?? e);
  process.exit(1);
});
