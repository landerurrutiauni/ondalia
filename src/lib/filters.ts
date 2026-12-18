// Filtros de Películas y Series: género, década, valoración, persona
// (actor o director) y orden. Solo se ofrecen los que la lista puede
// responder (un M3U no trae géneros ni valoraciones; una cuenta Xtream, casi
// siempre sí).
import type { Item, People } from './api';
import { fold } from './text';

export type Sort = 'list' | 'added' | 'year' | 'rating' | 'name';

export interface Filters {
  /** Género en minúsculas (clave), o `null` para cualquiera. */
  genre: string | null;
  /** Primer año de la década (2020, 2010…), o `null`. */
  decade: number | null;
  /** Valoración mínima (sobre 10), o `null`. */
  rating: number | null;
  /** Actor o director, sin mayúsculas ni tildes (ver `fold`), o `null`. */
  person: string | null;
  sort: Sort;
}

export const NO_FILTERS: Filters = { genre: null, decade: null, rating: null, person: null, sort: 'list' };

export function isActive(f: Filters): boolean {
  return f.genre !== null || f.decade !== null || f.rating !== null || f.person !== null || f.sort !== 'list';
}

/** Dónde buscar el reparto que la lista no trae (películas de Xtream). */
export type PeopleLookup = Record<string, People>;

function names(s: string | undefined): string[] {
  if (!s) return [];
  return s
    .split(/[,;|]+/)
    .map((n) => n.trim())
    .filter((n) => n.length > 1);
}

/** Actores y directores de un título. */
export function itemPeople(it: Item, lookup: PeopleLookup): { cast: string[]; director: string[] } {
  const extra = lookup[it.id];
  return {
    cast: names(it.cast ?? extra?.cast),
    director: names(it.director ?? extra?.director),
  };
}

export interface PersonFacet {
  key: string;
  label: string;
  count: number;
  /** Sale como director en alguno. */
  director: boolean;
}

/** Valoraciones mínimas que se ofrecen. */
export const RATING_STEPS = [9, 8, 7, 6];

// Muchas listas ponen el año en el nombre: «El viaje (2021)».
const YEAR_IN_NAME = /[([]\s*((?:19|20)\d{2})\s*[)\]]/;

export function itemYear(it: Item): number | null {
  const y = Number.parseInt(it.year ?? '', 10);
  if (y >= 1900 && y <= 2100) return y;
  const m = YEAR_IN_NAME.exec(it.name);
  return m ? Number(m[1]) : null;
}

export function itemRating(it: Item): number | null {
  const r = Number.parseFloat((it.rating ?? '').replace(',', '.'));
  return r > 0 ? r : null;
}

/** Géneros de un título: «Drama, Thriller» o «Acción / Aventura». */
export function itemGenres(it: Item): string[] {
  if (!it.genre) return [];
  return it.genre
    .split(/[,/|&]+/)
    .map((g) => g.trim())
    .filter((g) => g.length > 1);
}

export interface Facets {
  /** Géneros de más a menos frecuentes: clave en minúsculas y nombre a mostrar. */
  genres: { key: string; label: string; count: number }[];
  /** Décadas presentes, de la más reciente a la más antigua. */
  decades: number[];
  hasRating: boolean;
  hasAdded: boolean;
  hasYear: boolean;
  /** Actores y directores, de los que más salen a los que menos. */
  people: PersonFacet[];
}

export function facets(items: Item[], lookup: PeopleLookup = {}): Facets {
  const genres = new Map<string, { key: string; label: string; count: number }>();
  const people = new Map<string, PersonFacet>();
  const decades = new Set<number>();
  let hasRating = false;
  let hasAdded = false;
  for (const it of items) {
    for (const g of itemGenres(it)) {
      const key = g.toLocaleLowerCase();
      const entry = genres.get(key);
      if (entry) entry.count++;
      else genres.set(key, { key, label: g.charAt(0).toLocaleUpperCase() + g.slice(1), count: 1 });
    }
    const y = itemYear(it);
    if (y !== null) decades.add(Math.floor(y / 10) * 10);
    if (!hasRating && itemRating(it) !== null) hasRating = true;
    if (!hasAdded && it.added) hasAdded = true;
    // Cada persona cuenta una vez por título, aunque actúe y dirija.
    const p = itemPeople(it, lookup);
    const seen = new Map<string, { label: string; director: boolean }>();
    for (const n of p.cast) seen.set(fold(n), { label: n, director: false });
    for (const n of p.director) {
      const key = fold(n);
      seen.set(key, { label: seen.get(key)?.label ?? n, director: true });
    }
    for (const [key, { label, director }] of seen) {
      const entry = people.get(key);
      if (entry) {
        entry.count++;
        entry.director ||= director;
      } else people.set(key, { key, label, count: 1, director });
    }
  }
  return {
    genres: [...genres.values()].sort((a, b) => b.count - a.count || a.label.localeCompare(b.label)),
    decades: [...decades].sort((a, b) => b - a),
    hasRating,
    hasAdded,
    hasYear: decades.size > 0,
    people: [...people.values()].sort((a, b) => b.count - a.count || a.label.localeCompare(b.label)),
  };
}

export function applyFilters(
  items: Item[],
  f: Filters,
  collator: Intl.Collator,
  lookup: PeopleLookup = {},
): Item[] {
  let out = items;
  if (f.person !== null) {
    const key = f.person;
    out = out.filter((it) => {
      const p = itemPeople(it, lookup);
      return p.cast.some((n) => fold(n) === key) || p.director.some((n) => fold(n) === key);
    });
  }
  if (f.genre !== null) {
    const key = f.genre;
    out = out.filter((it) => itemGenres(it).some((g) => g.toLocaleLowerCase() === key));
  }
  if (f.decade !== null) {
    const from = f.decade;
    out = out.filter((it) => {
      const y = itemYear(it);
      return y !== null && y >= from && y < from + 10;
    });
  }
  if (f.rating !== null) {
    const min = f.rating;
    out = out.filter((it) => (itemRating(it) ?? 0) >= min);
  }
  // Los que no tienen el dato van al final, en el orden de la lista.
  const desc = (get: (it: Item) => number | null | undefined) => (a: Item, b: Item) => {
    const x = get(a);
    const y = get(b);
    if (x == null) return y == null ? 0 : 1;
    if (y == null) return -1;
    return y - x;
  };
  switch (f.sort) {
    case 'added':
      return [...out].sort(desc((it) => it.added));
    case 'year':
      return [...out].sort(desc(itemYear));
    case 'rating':
      return [...out].sort(desc(itemRating));
    case 'name':
      return [...out].sort((a, b) => collator.compare(a.name, b.name));
    default:
      return out;
  }
}
