// Escribe update.json: la versión y la huella de cada archivo publicado. Es lo
// que se firma y lo que Ondalia comprueba antes de actualizarse (ver
// src-tauri/src/self_update.rs).
//
// Uso: node scripts/update-manifest.mjs <versión> <carpeta>
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const [version, dir] = process.argv.slice(2);
if (!version || !dir) throw new Error('Uso: node scripts/update-manifest.mjs <versión> <carpeta>');

const files = {};
for (const name of ['Ondalia-setup-windows-x64.exe', 'Ondalia-portable-windows-x64.zip']) {
  const bytes = readFileSync(join(dir, name));
  files[name] = { size: bytes.length, sha256: createHash('sha256').update(bytes).digest('hex') };
}
writeFileSync(join(dir, 'update.json'), JSON.stringify({ version, files }, null, 2));
console.log(`update.json de la ${version}:`, files);
