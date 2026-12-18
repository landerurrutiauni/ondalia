// Estado de la aplicación y acciones que hablan con el backend.

import { getCurrentWindow } from '@tauri-apps/api/window';
import { SvelteSet } from 'svelte/reactivity';
import {
  api,
  errorText,
  onPlayerStatus,
  type Account,
  type InitData,
  type Item,
  type Kind,
  type PlayerStatus,
  type People,
  type PlayRequest,
  type Season,
  type Source,
} from './api';
import { i18n, systemLang, t, type LangSetting } from './i18n.svelte';
import { NO_FILTERS, type Filters } from './filters';
import { fold } from './text';

export type View = 'home' | 'live' | 'movies' | 'series' | 'mylist' | 'search';
export type Layout = 'mini' | 'large';

export interface Group {
  name: string;
  items: Item[];
}

export interface Library {
  sourceId: string;
  items: Item[];
  byId: Map<string, Item>;
  byKind: Record<Kind, Item[]>;
  groups: Record<Kind, Group[]>;
  /** Nombre y categoría sin acentos y en minúsculas, para buscar. */
  keys: string[];
  account: Account | null;
  warnings: string[];
}

/** Lo que suena ahora. */
export interface Playing {
  item: Item;
  req: PlayRequest;
  /** Episodios de la serie, para pasar al siguiente. */
  seasons?: Season[];
  /** Canales entre los que se puede zapear. */
  zap?: Item[];
}

export const KINDS: Kind[] = ['live', 'movie', 'series'];

export { fold };

export function itemName(it: Item): string {
  return it.name || t('untitled');
}

export function groupName(g: string): string {
  return g || t('uncategorized');
}

function buildLibrary(data: Awaited<ReturnType<typeof api.loadLibrary>>): Library {
  const byId = new Map<string, Item>();
  const byKind: Record<Kind, Item[]> = { live: [], movie: [], series: [] };
  const groupMaps: Record<Kind, Map<string, Item[]>> = {
    live: new Map(),
    movie: new Map(),
    series: new Map(),
  };
  KINDS.forEach((k, i) => {
    for (const [name] of data.groups[i]) groupMaps[k].set(name, []);
  });
  const keys: string[] = new Array(data.items.length);
  data.items.forEach((it, i) => {
    byId.set(it.id, it);
    byKind[it.kind].push(it);
    let list = groupMaps[it.kind].get(it.group);
    if (!list) groupMaps[it.kind].set(it.group, (list = []));
    list.push(it);
    keys[i] = fold(`${it.name}\u0001${it.group}`);
  });
  const groups = {} as Record<Kind, Group[]>;
  for (const k of KINDS) {
    groups[k] = [...groupMaps[k]]
      .filter(([, items]) => items.length > 0)
      .map(([name, items]) => ({ name, items }));
  }
  return {
    sourceId: data.sourceId,
    items: data.items,
    byId,
    byKind,
    groups,
    keys,
    account: data.account,
    warnings: data.warnings,
  };
}

let toastSeq = 0;
let loadSeq = 0;

class AppState {
  init = $state.raw<InitData | null>(null);
  langSetting = $state<LangSetting>('auto');
  sources = $state<Source[]>([]);
  activeId = $state<string | null>(null);
  showLogos = $state(true);
  volume = $state(80);
  muted = $state(false);

  view = $state<View>('home');
  search = $state('');
  /** La página se ha desplazado: la barra de arriba se vuelve opaca. */
  scrolled = $state(false);
  /** Categoría abierta en Películas / Series (null: filas por categoría). */
  category = $state<Record<Kind, string | null>>({ live: null, movie: null, series: null });
  filters = $state<Record<'movie' | 'series', Filters>>({ movie: { ...NO_FILTERS }, series: { ...NO_FILTERS } });
  /** Reparto de las películas de Xtream que ya se conoce, por id. */
  people = $state.raw<Record<string, People>>({});
  /** Descarga del reparto en curso: cuántas películas van de cuántas. */
  peopleScan = $state<{ done: number; total: number } | null>(null);
  private scanSeq = 0;

  loading = $state(false);
  loadError = $state<string | null>(null);
  lib = $state.raw<Library | null>(null);
  favorites = new SvelteSet<string>();

  detail = $state.raw<Item | null>(null);
  form = $state.raw<{ editing: Source | null } | null>(null);
  settingsOpen = $state(false);
  confirmDelete = $state.raw<Source | null>(null);
  toasts = $state<{ id: number; text: string }[]>([]);

  playing = $state.raw<Playing | null>(null);
  layout = $state<Layout>('large');
  /**
   * Audio y subtítulos elegidos, para mantenerlos en el siguiente episodio o
   * película mientras la app siga abierta. `subtitle`: `null` = sin
   * subtítulos; `undefined` = lo que traiga el vídeo.
   */
  trackPrefs = $state<{ subtitle?: string | null; audio?: string }>({});
  status = $state.raw<PlayerStatus | null>(null);
  fullscreen = $state(false);

  /** Está la pantalla de bienvenida (sin listas). */
  get welcome() {
    return this.init !== null && this.sources.length === 0;
  }

  get activeSource(): Source | null {
    return this.sources.find((s) => s.id === this.activeId) ?? null;
  }

  // ---- arranque ---------------------------------------------------------

  async start() {
    const init = await api.init();
    this.init = init;
    this.sources = init.sources;
    this.activeId = init.active;
    this.showLogos = init.showLogos;
    this.volume = init.volume;
    this.muted = init.muted;
    const forced = init.dev.lang === 'es' || init.dev.lang === 'en' ? init.dev.lang : null;
    await this.setLang((forced ?? init.lang) as LangSetting);

    onPlayerStatus((s) => {
      if (this.playing) this.status = s;
    });
    getCurrentWindow()
      .onResized(async () => {
        this.fullscreen = await getCurrentWindow().isFullscreen();
      })
      .catch(() => {});

    const view = init.dev.view;
    if (view === 'live' || view === 'movies' || view === 'series' || view === 'mylist') {
      this.view = view;
    } else if (view === 'settings') {
      this.settingsOpen = true;
    } else if (view === 'form') {
      this.form = { editing: null };
    }
    if (this.activeId) await this.loadLibrary(this.activeId);
    this.devAfterLoad();
  }

  /** Opciones de desarrollo que necesitan la lista ya cargada. */
  private devAfterLoad() {
    const dev = this.init?.dev;
    const lib = this.lib;
    if (!dev || !lib) return;
    if (dev.view === 'search') this.search = lib.items[0]?.name.slice(0, 4) ?? '';
    if (dev.view === 'detail') {
      this.detail =
        lib.items.find((i) => i.kind === 'series' && i.backdrop) ??
        lib.items.find((i) => i.kind !== 'live' && (i.backdrop || i.logo)) ??
        lib.items.find((i) => i.kind !== 'live') ??
        null;
    }
    if (dev.play) {
      const pool =
        this.view === 'movies' ? lib.byKind.movie : this.view === 'series' ? lib.byKind.series : lib.byKind.live;
      const first = pool[0] ?? lib.items[0];
      if (!first) return;
      const layout: Layout = dev.play === 'mini' && first.kind === 'live' ? 'mini' : 'large';
      if (layout === 'mini') this.view = 'live';
      this.play(first, { layout, zap: first.kind === 'live' ? lib.byKind.live : undefined });
      if (dev.play === 'full') this.setFullscreen(true);
      if (dev.seek != null) {
        const ms = dev.seek * 1000;
        const stop = $effect.root(() => {
          $effect(() => {
            if (this.status?.phase === 'playing' && this.status.seekable) {
              api.playerSeek(ms, false);
              stop();
            }
          });
        });
      }
    }
  }

  async setLang(setting: LangSetting) {
    this.langSetting = setting;
    i18n.lang = setting === 'auto' ? systemLang() : setting;
    document.documentElement.lang = i18n.lang;
    await api.setLang(setting, i18n.lang).catch(() => {});
  }

  // ---- listas -----------------------------------------------------------

  async loadLibrary(id: string) {
    const seq = ++loadSeq;
    this.loading = true;
    this.loadError = null;
    this.lib = null;
    this.favorites.clear();
    try {
      const data = await api.loadLibrary(id);
      if (seq !== loadSeq) return;
      this.lib = buildLibrary(data);
      for (const f of data.favorites) this.favorites.add(f);
      this.people = {};
      if (this.activeSource?.kind === 'xtream') {
        api
          .peopleKnown()
          .then((p) => seq === loadSeq && (this.people = p))
          .catch(() => {});
      }
    } catch (e) {
      if (seq !== loadSeq) return;
      this.loadError = errorText(e);
    } finally {
      if (seq === loadSeq) this.loading = false;
    }
  }

  reload() {
    if (this.activeId) this.loadLibrary(this.activeId);
  }

  // ---- reparto de las películas -----------------------------------------
  // La lista de películas de Xtream no trae actores ni directores: se piden
  // ficha a ficha, en tandas, y el programa los guarda para la próxima vez.

  /** Películas de las que aún no se sabe el reparto. */
  peopleUnknown(): Item[] {
    if (this.activeSource?.kind !== 'xtream' || !this.lib) return [];
    return this.lib.byKind.movie.filter((it) => !it.cast && !it.director && !(it.id in this.people));
  }

  async scanPeople() {
    const seq = ++this.scanSeq;
    const todo = this.peopleUnknown().map((it) => it.id);
    const CHUNK = 30;
    this.peopleScan = { done: 0, total: todo.length };
    for (let i = 0; i < todo.length; i += CHUNK) {
      const last = i + CHUNK >= todo.length;
      try {
        const found = await api.peopleFetch(todo.slice(i, i + CHUNK), last);
        if (seq !== this.scanSeq) return;
        this.people = { ...this.people, ...found };
      } catch {
        if (seq !== this.scanSeq) return;
      }
      this.peopleScan = { done: Math.min(i + CHUNK, todo.length), total: todo.length };
    }
    if (seq === this.scanSeq) this.peopleScan = null;
  }

  stopPeopleScan() {
    this.scanSeq++;
    this.peopleScan = null;
  }

  /** Lo que trae una ficha abierta también cuenta. */
  notePeople(id: string, p: People) {
    if (!(id in this.people)) this.people = { ...this.people, [id]: p };
  }

  /** Películas o series en las que sale esta persona. */
  showPerson(kind: 'movie' | 'series', name: string) {
    this.detail = null;
    this.go(kind === 'movie' ? 'movies' : 'series');
    this.filters = { ...this.filters, [kind]: { ...NO_FILTERS, person: fold(name.trim()) } };
  }

  async selectSource(id: string) {
    if (id === this.activeId && this.lib) return;
    this.closePlayer();
    this.stopPeopleScan();
    this.detail = null;
    this.activeId = id;
    this.view = 'home';
    this.search = '';
    this.category = { live: null, movie: null, series: null };
    this.filters = { movie: { ...NO_FILTERS }, series: { ...NO_FILTERS } };
    await api.setActiveSource(id);
    await this.loadLibrary(id);
  }

  async saveSource(form: Parameters<typeof api.saveSource>[0]) {
    const src = await api.saveSource(form);
    const i = this.sources.findIndex((s) => s.id === src.id);
    if (i >= 0) this.sources[i] = src;
    else this.sources.push(src);
    this.form = null;
    this.toast(t('toast.saved'));
    this.closePlayer();
    this.activeId = src.id;
    this.view = 'home';
    this.search = '';
    await this.loadLibrary(src.id);
  }

  async deleteSource(src: Source) {
    const wasActive = src.id === this.activeId;
    const next = await api.deleteSource(src.id);
    this.sources = this.sources.filter((s) => s.id !== src.id);
    this.confirmDelete = null;
    if (this.form?.editing?.id === src.id) this.form = null;
    this.toast(t('toast.deleted'));
    if (wasActive) {
      this.closePlayer();
      this.activeId = next;
      this.lib = null;
      this.loadError = null;
      this.view = 'home';
      if (next) await this.loadLibrary(next);
    }
  }

  async toggleFavorite(item: Item) {
    const now = await api.toggleFavorite(item.id);
    if (now) this.favorites.add(item.id);
    else this.favorites.delete(item.id);
    this.toast(now ? t('toast.added') : t('toast.removed'));
  }

  toast(text: string) {
    const id = ++toastSeq;
    this.toasts.push({ id, text });
    setTimeout(() => {
      this.toasts = this.toasts.filter((x) => x.id !== id);
    }, 2600);
  }

  go(view: View) {
    this.view = view;
    this.detail = null;
    if (view !== 'search') this.search = '';
    if (view !== 'live' && this.playing && this.layout === 'mini') this.closePlayer();
    if (view === 'movies' || view === 'series') {
      const kind = view === 'movies' ? 'movie' : 'series';
      this.category = { ...this.category, [kind]: null };
      this.filters = { ...this.filters, [kind]: { ...NO_FILTERS } };
    }
  }

  // ---- reproductor ------------------------------------------------------

  async play(
    item: Item,
    opts: { layout?: Layout; season?: number; episode?: number; seasons?: Season[]; zap?: Item[] } = {},
  ) {
    let title = itemName(item);
    let subtitle = item.kind === 'live' ? t('live') : groupName(item.group);
    if (opts.seasons && opts.season != null && opts.episode != null) {
      const s = opts.seasons[opts.season];
      const ep = s?.episodes[opts.episode];
      if (ep) {
        const code = t('player.episodeShort', { s: s.number || '1', e: ep.num || opts.episode + 1 });
        subtitle = ep.title && ep.title !== title ? `${code}  ${ep.title}` : code;
      }
    }
    const req: PlayRequest = {
      itemId: item.id,
      season: opts.season,
      episode: opts.episode,
      title,
      subtitle,
    };
    this.layout = opts.layout ?? (item.kind === 'live' && this.view === 'live' ? 'mini' : 'large');
    this.playing = {
      item,
      req,
      seasons: opts.seasons,
      zap: opts.zap ?? this.playing?.zap,
    };
    this.detail = null;
    this.status = {
      phase: 'connecting',
      message: null,
      checking: false,
      time: 0,
      length: 0,
      seekable: false,
      paused: false,
      buffering: false,
      itemId: item.id,
      subtitles: [],
      subtitle: -1,
      audioTracks: [],
      audioTrack: -1,
    };
    try {
      await api.playerOpen(req);
    } catch (e) {
      this.status = { ...this.status, phase: 'failed', message: errorText(e) };
    }
  }

  /** Abrir un elemento: los canales se ven, lo demás abre su ficha. */
  open(item: Item, zap?: Item[]) {
    if (item.kind === 'live') {
      const list = zap ?? this.lib?.groups.live.find((g) => g.name === item.group)?.items;
      this.play(item, { zap: list });
    } else {
      this.detail = item;
    }
  }

  /** «Reproducir» en una ficha o en el cartel principal. */
  async playItem(item: Item) {
    if (item.kind === 'series' && item.episodes) {
      try {
        const seasons = await api.seriesInfo(item.id);
        const s = seasons.findIndex((x) => x.episodes.length > 0);
        if (s < 0) return;
        this.play(item, { layout: 'large', seasons, season: s, episode: 0 });
      } catch (e) {
        this.toast(errorText(e));
      }
    } else if (item.kind === 'live') {
      this.open(item);
    } else {
      this.play(item, { layout: 'large' });
    }
  }

  closePlayer() {
    if (!this.playing) return;
    this.playing = null;
    this.status = null;
    api.playerClose();
    if (this.fullscreen) this.setFullscreen(false);
  }

  /** Sale del modo grande: los canales vuelven a la vista previa. */
  back() {
    if (this.fullscreen) {
      this.setFullscreen(false);
      return;
    }
    if (this.playing?.item.kind === 'live' && this.view === 'live' && this.layout === 'large') {
      this.layout = 'mini';
    } else {
      this.closePlayer();
    }
  }

  async setFullscreen(on: boolean) {
    const w = getCurrentWindow();
    await w.setFullscreen(on).catch(() => {});
    this.fullscreen = await w.isFullscreen().catch(() => on);
    if (on && this.playing) this.layout = 'large';
  }

  setPaused(paused: boolean) {
    if (this.status) this.status = { ...this.status, paused };
    api.playerPause(paused);
  }

  setVolume(volume: number, muted = this.muted) {
    this.volume = Math.max(0, Math.min(100, Math.round(volume)));
    this.muted = muted;
    api.playerVolume(this.volume, this.muted);
  }

  zap(delta: number) {
    const p = this.playing;
    if (!p?.zap?.length || p.item.kind !== 'live') return;
    const i = p.zap.findIndex((x) => x.id === p.item.id);
    const next = p.zap[(i + delta + p.zap.length) % p.zap.length];
    if (next) this.play(next, { layout: this.layout, zap: p.zap });
  }

  /** Siguiente episodio de la serie que suena, si lo hay. */
  get nextEpisode(): { season: number; episode: number } | null {
    const p = this.playing;
    if (!p?.seasons || p.req.season == null || p.req.episode == null) return null;
    const s = p.seasons[p.req.season];
    if (s && p.req.episode + 1 < s.episodes.length) {
      return { season: p.req.season, episode: p.req.episode + 1 };
    }
    for (let i = p.req.season + 1; i < p.seasons.length; i++) {
      if (p.seasons[i].episodes.length) return { season: i, episode: 0 };
    }
    return null;
  }

  playNextEpisode() {
    const p = this.playing;
    const n = this.nextEpisode;
    if (p && n) this.play(p.item, { layout: 'large', seasons: p.seasons, ...n });
  }

  async openExternal() {
    const p = this.playing;
    if (!p) return;
    try {
      const app = await api.playExternal(p.req);
      this.toast(t('toast.external', { app }));
      this.closePlayer();
    } catch (e) {
      this.toast(errorText(e));
    }
  }
}

export const app = new AppState();
