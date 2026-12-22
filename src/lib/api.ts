// Órdenes al backend de Rust (src-tauri/src/commands.rs) y sus tipos.

import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

export type Kind = 'live' | 'movie' | 'series';
export type PlayerChoice = 'Auto' | 'Mpv' | 'Vlc' | 'Custom';

export interface Item {
  id: string;
  name: string;
  group: string;
  kind: Kind;
  num: number;
  logo?: string;
  plot?: string;
  rating?: string;
  year?: string;
  genre?: string;
  backdrop?: string;
  /** Cuándo se añadió al servidor (Xtream, segundos Unix). */
  added?: number;
  /** Reparto y dirección («Ana, Luis»), si la lista los trae. */
  cast?: string;
  director?: string;
  /** Canal con guía de programación. */
  epg?: boolean;
  /** Serie con temporadas que hay que pedir. */
  episodes?: boolean;
}

/** Reparto de una película (de su ficha). */
export interface People {
  cast?: string;
  director?: string;
}

export interface Account {
  status: string;
  expires: string | null;
  activeCons: string;
  maxConnections: string;
}

export interface LibraryData {
  sourceId: string;
  items: Item[];
  groups: [[string, number][], [string, number][], [string, number][]];
  account: Account | null;
  warnings: string[];
  favorites: string[];
  /** Categorías ocultas, como `tipo:categoría`. */
  hidden: string[];
  /** Lo visto en esta lista, lo último primero. */
  history: HistoryEntry[];
}

/** Por dónde va una película o un episodio, o un canal visto. */
export interface HistoryEntry {
  item: string;
  season?: number;
  episode?: number;
  /** «temporada:episodio» tal como los numera la serie («1:3»). */
  label?: string;
  /** Posición y duración en milisegundos (0 en los canales). */
  pos: number;
  len: number;
  done: boolean;
  /** Episodio visto que tiene otro detrás. */
  more: boolean;
  /** Segundos Unix. */
  at: number;
}

export interface Update {
  version: string;
  /** Página de la versión en GitHub. */
  url: string;
  /** Esta copia puede ponerla sola; si no, se descarga desde la página. */
  canInstall: boolean;
}

export interface Source {
  id: string;
  name: string;
  kind: 'm3u' | 'xtream';
  location: string;
  server: string;
  username: string;
  password: string;
  output: string;
}

export interface DevOptions {
  demo: string | null;
  view: string | null;
  play: string | null;
  seek: number | null;
  lang: string | null;
  updateUrl: string | null;
}

export interface InitData {
  version: string;
  lang: string;
  sources: Source[];
  active: string | null;
  player: PlayerChoice;
  playerPath: string;
  userAgent: string;
  defaultUserAgent: string;
  showLogos: boolean;
  volume: number;
  muted: boolean;
  checkUpdates: boolean;
  /** Se ha reabierto porque no se pudo poner la versión nueva. */
  updateFailed: boolean;
  hasPin: boolean;
  detected: { mpv: string | null; vlc: string | null };
  engine: { ok: boolean; version: string | null; error: string | null };
  dev: DevOptions;
}

export interface Episode {
  title: string | null;
  num: string;
  plot: string | null;
  image: string | null;
  duration: string | null;
}

export interface Season {
  number: string;
  episodes: Episode[];
}

export interface VodInfo {
  plot: string | null;
  cast: string | null;
  director: string | null;
  genre: string | null;
  year: string | null;
  rating: string | null;
  duration: string | null;
  backdrop: string | null;
}

export interface EpgEntry {
  start: string;
  end: string;
  startTs: number | null;
  endTs: number | null;
  title: string;
  description: string;
}

export interface PlayerStatus {
  phase: 'connecting' | 'playing' | 'ended' | 'failed';
  message: string | null;
  checking: boolean;
  time: number;
  length: number;
  seekable: boolean;
  paused: boolean;
  buffering: boolean;
  itemId: string | null;
  /** Subtítulos del vídeo y el elegido (-1: desactivados). */
  subtitles: Track[];
  subtitle: number;
  /** Pistas de audio (idiomas) y la que suena. */
  audioTracks: Track[];
  audioTrack: number;
}

/** Pista de audio o subtítulos, con el nombre que le da VLC. */
export interface Track {
  id: number;
  name: string;
}

export interface SourceForm {
  editing: string | null;
  name: string;
  xtream: boolean;
  location: string;
  server: string;
  username: string;
  password: string;
  m3u8: boolean;
}

export interface PlayRequest {
  itemId: string;
  season?: number;
  episode?: number;
  title: string;
  subtitle: string;
  /** Seguir por donde se dejó (milisegundos). */
  startMs?: number;
}

export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** Los errores del backend llegan como texto ya traducido. */
export function errorText(e: unknown): string {
  if (typeof e === 'string') return e;
  if (e instanceof Error) return e.message;
  return String(e);
}

export const api = {
  init: () => invoke<InitData>('init'),
  setLang: (lang: string, resolved: string) => invoke<void>('set_lang', { lang, resolved }),
  updateSettings: (patch: {
    player?: PlayerChoice;
    playerPath?: string;
    userAgent?: string;
    showLogos?: boolean;
    checkUpdates?: boolean;
  }) => invoke<void>('update_settings', { patch }),
  checkUpdate: () => invoke<Update | null>('check_update'),
  /** Descarga y comprueba la versión nueva; `false` si se cancela. */
  updateDownload: (version: string) => invoke<boolean>('update_download', { version }),
  updateCancel: () => invoke<void>('update_cancel'),
  /** Cierra la app y abre la versión descargada. */
  updateApply: () => invoke<void>('update_apply'),
  openLink: (url: string) => invoke<void>('open_link', { url }),
  appClose: () => invoke<void>('app_close'),
  detectPlayers: () => invoke<{ mpv: string | null; vlc: string | null }>('detect_players'),

  saveSource: (form: SourceForm) => invoke<Source>('save_source', { form }),
  parseXtreamLink: (link: string) =>
    invoke<[string, string, string] | null>('parse_xtream_link', { link }),
  deleteSource: (id: string) => invoke<string | null>('delete_source', { id }),
  setActiveSource: (id: string) => invoke<void>('set_active_source', { id }),
  pickM3uFile: () => invoke<string | null>('pick_m3u_file'),

  loadLibrary: (sourceId: string) => invoke<LibraryData>('load_library', { sourceId }),
  toggleFavorite: (itemId: string) => invoke<boolean>('toggle_favorite', { itemId }),
  historyPut: (entry: HistoryEntry) => invoke<void>('history_put', { entry }),
  historyRemove: (itemId: string) => invoke<void>('history_remove', { itemId }),
  setHidden: (groups: string[], pin: string | null) => invoke<void>('set_hidden', { groups, pin }),
  checkPin: (pin: string) => invoke<boolean>('check_pin', { pin }),
  setPin: (current: string | null, next: string | null) => invoke<void>('set_pin', { current, new: next }),
  seriesInfo: (itemId: string) => invoke<Season[]>('series_info', { itemId }),
  vodInfo: (itemId: string) => invoke<VodInfo>('vod_info', { itemId }),
  peopleKnown: () => invoke<Record<string, People>>('people_known'),
  peopleFetch: (ids: string[], last: boolean) => invoke<Record<string, People>>('people_fetch', { ids, last }),
  shortEpg: (itemId: string) => invoke<EpgEntry[]>('short_epg', { itemId }),
  epgGrid: (itemIds: string[]) => invoke<Record<string, EpgEntry[]>>('epg_grid', { itemIds }),

  playerOpen: (req: PlayRequest) => invoke<void>('player_open', { req }),
  playerRect: (rect: Rect | null) => invoke<void>('player_rect', { rect }),
  playerPause: (paused: boolean) => invoke<void>('player_pause', { paused }),
  playerSubtitle: (id: number) => invoke<void>('player_subtitle', { id }),
  playerAudioTrack: (id: number) => invoke<void>('player_audio_track', { id }),
  playerSeek: (ms: number, relative: boolean) => invoke<void>('player_seek', { ms, relative }),
  playerVolume: (volume: number, muted: boolean) =>
    invoke<void>('player_volume', { volume, muted }),
  playerClose: () => invoke<void>('player_close'),
  playerRetry: () => invoke<void>('player_retry'),
  playExternal: (req: PlayRequest) => invoke<string>('play_external', { req }),
};

/** Se va a cerrar la app con algo puesto: hay que llamar a `api.appClose()`. */
export function onAppClosing(cb: () => void): Promise<UnlistenFn> {
  return listen('closing', () => cb());
}

export function onUpdateProgress(cb: (p: { done: number; total: number }) => void): Promise<UnlistenFn> {
  return listen<{ done: number; total: number }>('update-progress', (e) => cb(e.payload));
}

export function onPlayerStatus(cb: (s: PlayerStatus) => void): Promise<UnlistenFn> {
  return listen<PlayerStatus>('player', (e) => cb(e.payload));
}
