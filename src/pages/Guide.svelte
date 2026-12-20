<!--
  Guía de programación en parrilla: una fila por canal y el tiempo en
  horizontal, desde media hora antes de ahora hasta unas horas después.
  Arriba, la vista previa y el programa elegido. Un clic en un canal o en
  lo que dan ahora lo pone en la vista previa; doble clic, en grande.
  Solo se pide la guía de las filas que se ven, y se guarda un rato.
-->
<script module lang="ts">
  import type { EpgEntry } from '../lib/api';

  /** Guías ya pedidas (sobreviven al cambiar de pestaña). */
  const cache = new Map<string, { at: number; list: EpgEntry[] }>();
</script>

<script lang="ts">
  import Clock from '@lucide/svelte/icons/clock';
  import Maximize2 from '@lucide/svelte/icons/maximize-2';
  import Play from '@lucide/svelte/icons/play';
  import Tv from '@lucide/svelte/icons/tv';
  import { untrack } from 'svelte';
  import { api, type Item } from '../lib/api';
  import { app, itemName } from '../lib/store.svelte';
  import { i18n, t } from '../lib/i18n.svelte';
  import { fmtClock } from '../lib/time';
  import Img from '../components/Img.svelte';
  import MiniPlayer from '../player/MiniPlayer.svelte';

  let { channels }: { channels: Item[] } = $props();

  /** Píxeles por minuto, alto de fila y ancho de la columna de canales. */
  const PX = 4;
  const ROW = 60;
  const NAME_W = 230;
  const HOURS = 12;
  /** Cuánto vale una guía pedida antes de volver a pedirla (s). */
  const FRESH = 30 * 60;

  // La ventana se fija al abrir: desde la media hora anterior a «ahora - 30 min».
  const start = Math.floor((Date.now() / 1000 - 1800) / 1800) * 1800;
  const end = start + HOURS * 3600;
  const width = ((end - start) / 60) * PX;
  const x = (ts: number) => ((ts - start) / 60) * PX;
  const ticks = Array.from({ length: HOURS * 2 }, (_, i) => start + i * 1800);

  let now = $state(Date.now() / 1000);
  $effect(() => {
    const id = setInterval(() => (now = Date.now() / 1000), 30_000);
    return () => clearInterval(id);
  });

  const current = $derived(app.playing?.item.kind === 'live' ? app.playing.item : null);

  // ---- filas visibles ---------------------------------------------------
  let scroller = $state<HTMLDivElement>();
  let scrollTop = $state(0);
  let viewH = $state(500);
  const first = $derived(Math.max(0, Math.floor(scrollTop / ROW) - 3));
  const last = $derived(Math.min(channels.length, Math.ceil((scrollTop + viewH) / ROW) + 3));
  const visible = $derived(channels.slice(first, last));

  // ---- pedir la guía de lo que se ve ------------------------------------
  /** Sube cada vez que llega guía nueva, para volver a pintar. */
  let version = $state(0);
  const asking = new Set<string>();

  $effect(() => {
    const ids = visible.filter((c) => c.epg).map((c) => c.id);
    // Un momento de espera: al desplazarse rápido no se piden filas de paso.
    const timer = setTimeout(() => untrack(() => load(ids)), 200);
    return () => clearTimeout(timer);
  });

  async function load(ids: string[]) {
    const t0 = Date.now() / 1000;
    const want = ids.filter((id) => {
      const c = cache.get(id);
      return !asking.has(id) && !(c && t0 - c.at < FRESH);
    });
    if (!want.length) return;
    want.forEach((id) => asking.add(id));
    try {
      const got = await api.epgGrid(want);
      for (const id of want) cache.set(id, { at: t0, list: got[id] ?? [] });
    } catch {
      for (const id of want) cache.set(id, { at: t0, list: [] });
    } finally {
      want.forEach((id) => asking.delete(id));
      version++;
    }
  }

  /** Programas de un canal dentro de la ventana (null: aún no se sabe). */
  function progs(ch: Item): EpgEntry[] | null {
    void version;
    const c = cache.get(ch.id);
    if (!c) return null;
    return c.list.filter((e) => e.startTs != null && e.endTs != null && e.endTs > start && e.startTs < end);
  }

  const onNow = (e: EpgEntry) => e.startTs! <= now && now < e.endTs!;
  const slot = (e: EpgEntry) => `${fmtClock(e.startTs!, i18n.lang)} – ${fmtClock(e.endTs!, i18n.lang)}`;

  // ---- elegir y ver -------------------------------------------------------
  let sel = $state.raw<{ ch: Item; e: EpgEntry } | null>(null);

  /** Lo que se cuenta arriba: lo elegido o, si no, lo que da el canal que suena. */
  const shown = $derived.by(() => {
    if (sel) return sel;
    if (!current) return null;
    const e = progs(current)?.find(onNow);
    return e ? { ch: current, e } : null;
  });

  function watch(ch: Item, big = false) {
    if (current?.id === ch.id && app.playing) {
      if (big) app.layout = 'large';
      return;
    }
    app.play(ch, { layout: big ? 'large' : 'mini', zap: channels });
  }

  function pick(ch: Item, e: EpgEntry) {
    sel = { ch, e };
    // Lo que dan ahora se pone en la vista previa; lo de luego solo se cuenta.
    if (onNow(e)) watch(ch);
  }

  function toNow() {
    scroller?.scrollTo({ left: Math.max(0, x(Date.now() / 1000) - 30 * PX), behavior: 'smooth' });
  }

  $effect(() => {
    if (scroller) untrack(() => (scroller!.scrollLeft = Math.max(0, x(Date.now() / 1000) - 30 * PX)));
  });

  const day = $derived(
    new Date(now * 1000).toLocaleDateString(i18n.lang, { weekday: 'long', day: 'numeric', month: 'long' }),
  );
</script>

<div class="guide">
  <div class="top">
    <div class="screen">
      {#if app.playing && current && app.layout === 'mini'}
        <MiniPlayer />
      {:else}
        <div class="pick">
          <Tv size={34} strokeWidth={1.5} />
          <span>{t('live.pickHint')}</span>
        </div>
      {/if}
    </div>
    <div class="info">
      {#if shown}
        <p class="chan">
          <span class="badge">{shown.ch.num}</span>{itemName(shown.ch)}
          {#if onNow(shown.e)}<span class="now-tag">{t('live.now')}</span>{/if}
        </p>
        <h2>{shown.e.title}</h2>
        <p class="slot">{slot(shown.e)}</p>
        {#if shown.e.description}<p class="desc">{shown.e.description}</p>{/if}
        <div class="buttons">
          <button class="btn primary small" onclick={() => watch(shown.ch, true)}>
            <Maximize2 size={16} />{t('guide.watchBig')}
          </button>
          {#if current?.id !== shown.ch.id}
            <button class="btn secondary small" onclick={() => watch(shown.ch)}>
              <Play size={16} fill="currentColor" strokeWidth={0} />{t('guide.watch')}
            </button>
          {/if}
        </div>
      {:else}
        <p class="muted">{t('guide.pick')}</p>
      {/if}
    </div>
  </div>

  <div class="toolbar">
    <span class="day">{day}</span>
    <button class="btn ghost small" onclick={toNow}><Clock size={16} />{t('guide.toNow')}</button>
  </div>

  <div
    class="grid"
    bind:this={scroller}
    bind:clientHeight={viewH}
    onscroll={() => (scrollTop = scroller!.scrollTop)}
  >
    <div class="ruler" style="width:{NAME_W + width}px">
      <span class="corner" style="width:{NAME_W}px"></span>
      {#each ticks as tk}
        <span class="tick" style="left:{NAME_W + x(tk)}px">{fmtClock(tk, i18n.lang)}</span>
      {/each}
      {#if now > start && now < end}
        <span class="now-mark" style="left:{NAME_W + x(now)}px"></span>
      {/if}
    </div>
    <div class="body" style="height:{channels.length * ROW}px;width:{NAME_W + width}px">
      {#if now > start && now < end}
        <div class="now-line" style="left:{NAME_W + x(now)}px"></div>
      {/if}
      {#each visible as ch, i (ch.id)}
        {@const list = progs(ch)}
        <div class="row" class:on={current?.id === ch.id} style="top:{(first + i) * ROW}px;height:{ROW}px">
          <button
            class="chan-cell"
            style="width:{NAME_W}px"
            onclick={() => watch(ch)}
            ondblclick={() => watch(ch, true)}
            title={itemName(ch)}
          >
            <span class="num">{ch.num}</span>
            <span class="logo"><Img src={ch.logo} title={itemName(ch)} fit="contain" monogram /></span>
            <span class="name">{itemName(ch)}</span>
          </button>
          <div class="progs" style="left:{NAME_W}px;width:{width}px">
            {#if !ch.epg || (list && list.length === 0)}
              <span class="empty">{t('guide.noInfo')}</span>
            {:else if list}
              {#each list as e (e.startTs)}
                {@const l = Math.max(0, x(e.startTs!))}
                {@const r = Math.min(width, x(e.endTs!))}
                <button
                  class="prog"
                  class:past={e.endTs! <= now}
                  class:live={onNow(e)}
                  class:sel={sel?.e === e}
                  style="left:{l}px;width:{Math.max(0, r - l - 3)}px"
                  onclick={() => pick(ch, e)}
                  ondblclick={() => watch(ch, true)}
                  title="{e.title}  {slot(e)}"
                >
                  <span class="txt" style="left:{NAME_W + 10}px">
                    <strong>{e.title}</strong>
                    <small>{slot(e)}</small>
                  </span>
                </button>
              {/each}
            {:else}
              <span class="loading"></span>
            {/if}
          </div>
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .guide {
    display: flex;
    flex-direction: column;
    min-height: 0;
    height: 100%;
    padding: 18px var(--pad-x) 0 18px;
    border-left: 1px solid rgba(255, 255, 255, 0.06);
  }

  /* ---- arriba: vista previa y programa elegido ---- */
  .top {
    display: grid;
    grid-template-columns: minmax(260px, 400px) 1fr;
    gap: 24px;
    flex: none;
  }
  .screen {
    position: relative;
    aspect-ratio: 16 / 9;
    border-radius: var(--radius-lg);
    overflow: hidden;
    box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.08);
  }
  .pick {
    position: absolute;
    inset: 0;
    display: grid;
    place-content: center;
    justify-items: center;
    gap: 10px;
    padding: 20px;
    text-align: center;
    font-size: 0.9rem;
    color: var(--text-3);
    background: radial-gradient(70% 90% at 50% 0%, #262626, #181818);
  }
  .info {
    min-width: 0;
    align-self: center;
  }
  .chan {
    display: flex;
    align-items: center;
    gap: 10px;
    color: var(--text-2);
    font-weight: 600;
  }
  .badge {
    padding: 2px 7px;
    border-radius: 4px;
    background: #2c2c2c;
    font-size: 0.8rem;
    font-variant-numeric: tabular-nums;
    color: #ddd;
  }
  .now-tag {
    padding: 2px 8px;
    border-radius: 4px;
    background: var(--accent);
    color: #fff;
    font-size: 0.75rem;
    font-weight: 700;
  }
  h2 {
    margin-top: 10px;
    font-size: 1.5rem;
    font-weight: 780;
    line-height: 1.15;
    letter-spacing: -0.02em;
  }
  .slot {
    margin-top: 6px;
    color: var(--text-2);
    font-variant-numeric: tabular-nums;
  }
  .desc {
    margin-top: 10px;
    max-width: 70ch;
    color: #d6d6d6;
    line-height: 1.5;
    display: -webkit-box;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .buttons {
    display: flex;
    gap: 8px;
    margin-top: 14px;
  }
  .muted {
    color: var(--text-3);
  }

  .toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin: 16px 0 8px;
    flex: none;
  }
  .day {
    font-weight: 650;
    color: var(--text-2);
  }
  .day::first-letter {
    text-transform: uppercase;
  }

  /* ---- parrilla ---- */
  .grid {
    position: relative;
    flex: 1;
    min-height: 0;
    overflow: auto;
    border-radius: var(--radius) var(--radius) 0 0;
    background: #161616;
  }
  .ruler {
    position: sticky;
    top: 0;
    z-index: 4;
    height: 34px;
    background: #1c1c1c;
    border-bottom: 1px solid var(--line);
  }
  .corner {
    position: sticky;
    left: 0;
    z-index: 2;
    display: block;
    height: 100%;
    background: #1c1c1c;
    border-right: 1px solid var(--line);
  }
  .tick {
    position: absolute;
    top: 0;
    height: 100%;
    display: flex;
    align-items: center;
    padding-left: 8px;
    font-size: 0.82rem;
    color: var(--text-2);
    border-left: 1px solid var(--line);
    font-variant-numeric: tabular-nums;
  }
  .now-mark {
    position: absolute;
    bottom: -1px;
    width: 0;
    height: 0;
    margin-left: -6px;
    border: 6px solid transparent;
    border-bottom-color: var(--accent-hi);
  }
  .body {
    position: relative;
  }
  .now-line {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 2px;
    margin-left: -1px;
    background: var(--accent-hi);
    z-index: 2;
    pointer-events: none;
  }
  .row {
    position: absolute;
    left: 0;
    right: 0;
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
  }
  .chan-cell {
    position: sticky;
    left: 0;
    z-index: 3;
    display: flex;
    align-items: center;
    gap: 10px;
    height: 100%;
    padding: 0 12px 0 6px;
    background: #1a1a1a;
    border-right: 1px solid var(--line);
    text-align: left;
    color: #e5e5e5;
  }
  .chan-cell:hover {
    background: #242424;
  }
  .row.on .chan-cell {
    background: #2a1d3d;
    color: #fff;
  }
  .num {
    width: 30px;
    text-align: right;
    font-size: 0.8rem;
    color: var(--text-3);
    font-variant-numeric: tabular-nums;
    flex: none;
  }
  .row.on .num {
    color: var(--accent-hi);
  }
  .logo {
    width: 56px;
    height: 32px;
    border-radius: 3px;
    overflow: hidden;
    flex: none;
  }
  .logo :global(img) {
    padding: 3px 5px;
  }
  .logo :global(.fallback.mono) {
    font-size: 0.75rem;
    color: rgba(255, 255, 255, 0.4);
  }
  .name {
    flex: 1;
    min-width: 0;
    font-size: 0.9rem;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .progs {
    position: absolute;
    top: 0;
    bottom: 0;
  }
  .prog {
    position: absolute;
    top: 5px;
    bottom: 5px;
    display: flex;
    align-items: center;
    padding: 0 10px;
    border-radius: 5px;
    background: #262626;
    text-align: left;
    /* clip y no hidden: así el título puede quedarse pegado al borde. */
    overflow: clip;
    color: #e8e8e8;
  }
  /* El título no se corta si el programa empezó antes de lo que se ve. */
  .txt {
    position: sticky;
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    max-width: 100%;
  }
  .prog:hover {
    background: #313131;
  }
  .prog.past {
    background: #1e1e1e;
    color: var(--text-3);
  }
  .prog.live {
    background: #33264a;
  }
  .prog.live:hover {
    background: #3d2d58;
  }
  .prog.sel {
    box-shadow: inset 0 0 0 2px var(--accent-hi);
  }
  .prog strong,
  .prog small {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .prog strong {
    font-size: 0.88rem;
    font-weight: 650;
  }
  .prog small {
    font-size: 0.76rem;
    color: var(--text-2);
    font-variant-numeric: tabular-nums;
  }
  .prog.past small {
    color: var(--text-3);
  }
  .empty,
  .loading {
    position: absolute;
    top: 5px;
    bottom: 5px;
    left: 0;
    right: 0;
    display: flex;
    align-items: center;
    padding: 0 12px;
    border-radius: 5px;
    font-size: 0.85rem;
    color: var(--text-3);
    background: repeating-linear-gradient(-45deg, #1b1b1b 0 10px, #191919 10px 20px);
  }
  .loading {
    background: linear-gradient(90deg, #1c1c1c, #232323, #1c1c1c);
    background-size: 200% 100%;
    animation: shimmer 1.4s linear infinite;
  }
  @keyframes shimmer {
    to {
      background-position: -200% 0;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .loading {
      animation: none;
    }
  }
</style>
