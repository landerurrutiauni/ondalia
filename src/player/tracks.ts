// Nombres de pista legibles. VLC las llama «Pista 1 - [Español]» o, si el
// archivo les da título, «Forzados - [English]»; aquí queda «Español» o
// «Forzados (English)». Si dos acaban igual, se deja el nombre de VLC.
import type { Track } from '../lib/api';

export interface LabeledTrack extends Track {
  label: string;
}

const LANG = /^(.*?)\s*-\s*\[(.+)\]\s*$/;
const GENERIC = /^(track|pista|subtitle|subtítulo|audio)\s*\d*$/i;

function label(name: string): string {
  const m = LANG.exec(name);
  if (!m) return name.trim();
  const [, title, lang] = m;
  return !title || GENERIC.test(title.trim()) ? lang.trim() : `${title.trim()} (${lang.trim()})`;
}

export function trackLabels(tracks: Track[]): LabeledTrack[] {
  const out = tracks.map((tr) => ({ ...tr, label: label(tr.name) || `#${tr.id}` }));
  const seen = new Map<string, number>();
  for (const tr of out) seen.set(tr.label, (seen.get(tr.label) ?? 0) + 1);
  return out.map((tr) => ((seen.get(tr.label) ?? 0) > 1 ? { ...tr, label: tr.name || tr.label } : tr));
}
