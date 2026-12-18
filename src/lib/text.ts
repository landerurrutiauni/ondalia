// Comparar textos sin mayúsculas ni tildes («Álex» = «alex»).
export function fold(s: string): string {
  return s.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLowerCase();
}
