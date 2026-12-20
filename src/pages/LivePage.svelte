<!--
  TV en directo: categorías, lista de canales y vista previa con la guía.
  Un clic en un canal lo pone en la vista previa; doble clic o Intro, en
  grande. Las flechas recorren la lista.
-->
<script lang="ts">
  import Search from '@lucide/svelte/icons/search';
  import Star from '@lucide/svelte/icons/star';
  import Plus from '@lucide/svelte/icons/plus';
  import Check from '@lucide/svelte/icons/check';
  import Maximize2 from '@lucide/svelte/icons/maximize-2';
  import Tv from '@lucide/svelte/icons/tv';
  import History from '@lucide/svelte/icons/history';
  import { api, type EpgEntry, type Item } from '../lib/api';
  import { app, fold, groupName, itemName } from '../lib/store.svelte';
  import { i18n, t, tn } from '../lib/i18n.svelte';
  import { fmtClock } from '../lib/time';
  import Img from '../components/Img.svelte';
  import Empty from '../components/Empty.svelte';
  import MiniPlayer from '../player/MiniPlayer.svelte';
  import Guide from './Guide.svelte';

  const ALL = '\u0000all';
  const FAV = '\u0000fav';
  const RECENT = '\u0000recent';

  const lib = $derived(app.lib!);
  let cat = $state(ALL);
  let filter = $state('');
  /** Lista de canales o guía en parrilla (si la lista trae guía). */
  let tab = $state<'channels' | 'guide'>('channels');
  const hasGuide = $derived(lib.byKind.live.some((i) => i.epg));

  const favs = $derived(lib.byKind.live.filter((i) => app.favorites.has(i.id)));
  const recent = $derived(app.recentChannels);
  const base = $derived(
    cat === ALL
      ? lib.byKind.live
      : cat === FAV
        ? favs
        : cat === RECENT
          ? recent
          : (lib.groups.live.find((g) => g.name === cat)?.items ?? []),
  );
  const channels = $derived.by(() => {
    const words = fold(filter).split(/\s+/).filter(Boolean);
    if (!words.length) return base;
    return base.filter((i) => {
      const k = fold(i.name);
      return words.every((w) => k.includes(w) || String(i.num) === w);
    });
  });

  // ---- lista virtual --------------------------------------------------
  const ROW = 58;
  let scroller = $state<HTMLDivElement>();
  let scrollTop = $state(0);
  let viewH = $state(600);
  const first = $derived(Math.max(0, Math.floor(scrollTop / ROW) - 6));
  const last = $derived(Math.min(channels.length, Math.ceil((scrollTop + viewH) / ROW) + 6));
  const visible = $derived(channels.slice(first, last));

  let cursor = $state(0);
  $effect(() => {
    void channels;
    cursor = 0;
    if (scroller) scroller.scrollTop = 0;
  });

  function ensureVisible(i: number) {
    if (!scroller) return;
    const top = i * ROW;
    if (top < scroller.scrollTop) scroller.scrollTop = top;
    else if (top + ROW > scroller.scrollTop + scroller.clientHeight) scroller.scrollTop = top + ROW - scroller.clientHeight;
  }

  const current = $derived(app.playing?.item.kind === 'live' ? app.playing.item : null);

  function play(ch: Item, big = false) {
    if (current?.id === ch.id && app.playing) {
      if (big) app.layout = 'large';
      return;
    }
    app.play(ch, { layout: big ? 'large' : 'mini', zap: channels });
  }

  // Retroceso: al último canal visto (en grande ya lo hace el reproductor).
  function windowKey(e: KeyboardEvent) {
    if (e.key !== 'Backspace' || e.defaultPrevented) return;
    if (app.playing && app.layout === 'large') return;
    if ((e.target as HTMLElement).closest('input, textarea, select, [contenteditable]')) return;
    if (document.querySelector('[role=dialog]')) return;
    e.preventDefault();
    app.lastChannel();
  }

  function listKey(e: KeyboardEvent) {
    const n = channels.length;
    if (!n) return;
    const page = Math.max(1, Math.floor(viewH / ROW) - 1);
    let next = cursor;
    if (e.key === 'ArrowDown') next = Math.min(n - 1, cursor + 1);
    else if (e.key === 'ArrowUp') next = Math.max(0, cursor - 1);
    else if (e.key === 'PageDown') next = Math.min(n - 1, cursor + page);
    else if (e.key === 'PageUp') next = Math.max(0, cursor - page);
    else if (e.key === 'Home') next = 0;
    else if (e.key === 'End') next = n - 1;
    else if (e.key === 'Enter') {
      e.preventDefault();
      play(channels[cursor], current?.id === channels[cursor].id);
      return;
    } else return;
    e.preventDefault();
    cursor = next;
    ensureVisible(next);
  }

  // ---- guía de programación --------------------------------------------
  let epg = $state<EpgEntry[] | null>(null);
  let epgLoading = $state(false);
  let now = $state(Date.now() / 1000);
  $effect(() => {
    const id = setInterval(() => (now = Date.now() / 1000), 30_000);
    return () => clearInterval(id);
  });
  $effect(() => {
    const ch = current;
    epg = null;
    if (!ch?.epg) return;
    epgLoading = true;
    let alive = true;
    // Un momento de espera: al zapear rápido no se piden guías de más.
    const timer = setTimeout(() => {
      api
        .shortEpg(ch.id)
        .then((list) => alive && (epg = list))
        .catch(() => alive && (epg = []))
        .finally(() => alive && (epgLoading = false));
    }, 350);
    return () => {
      alive = false;
      clearTimeout(timer);
    };
  });
  const upcoming = $derived(
    (epg ?? []).filter((e) => e.endTs == null || e.endTs > now).slice(0, 4),
  );
  function progress(e: EpgEntry): number | null {
    if (e.startTs == null || e.endTs == null || e.endTs <= e.startTs) return null;
    const p = (now - e.startTs) / (e.endTs - e.startTs);
    return p >= 0 && p <= 1 ? p : null;
  }
  function slot(e: EpgEntry): string {
    if (e.startTs != null && e.endTs != null) return `${fmtClock(e.startTs, i18n.lang)} – ${fmtClock(e.endTs, i18n.lang)}`;
    return [e.start, e.end].filter(Boolean).join(' – ');
  }
</script>

<svelte:window onkeydown={windowKey} />

{#if lib.byKind.live.length === 0}
  <Empty title={t('browse.empty', { what: t('what.live') })} body={t('browse.emptyHint')} />
{:else}
  <div class="live-page">
    <aside class="cats" aria-label={t('browse.categories')}>
      <h1>{t('nav.live')}</h1>
      {#if hasGuide}
        <div class="tabs" role="tablist">
          <button role="tab" aria-selected={tab === 'channels'} class:on={tab === 'channels'} onclick={() => (tab = 'channels')}>
            {t('live.channelsTab')}
          </button>
          <button role="tab" aria-selected={tab === 'guide'} class:on={tab === 'guide'} onclick={() => (tab = 'guide')}>
            {t('live.guideTab')}
          </button>
        </div>
      {/if}
      <div class="cat-list">
        {#if favs.length}
          <button class:on={cat === FAV} onclick={() => (cat = FAV)}>
            <Star size={16} /><span class="name">{t('live.favorites')}</span><span class="n">{favs.length}</span>
          </button>
        {/if}
        {#if recent.length}
          <button class:on={cat === RECENT} onclick={() => (cat = RECENT)}>
            <History size={16} /><span class="name">{t('live.recent')}</span><span class="n">{recent.length}</span>
          </button>
        {/if}
        <button class:on={cat === ALL} onclick={() => (cat = ALL)}>
          <Tv size={16} /><span class="name">{t('live.all')}</span><span class="n">{lib.byKind.live.length}</span>
        </button>
        {#each lib.groups.live as g (g.name)}
          <button class:on={cat === g.name} onclick={() => (cat = g.name)}>
            <span class="name">{groupName(g.name)}</span><span class="n">{g.items.length}</span>
          </button>
        {/each}
      </div>
    </aside>

    {#if tab === 'guide' && hasGuide}
      <section class="guide-wrap">
        <Guide channels={base} />
      </section>
    {:else}
    <section class="channels">
      <label class="filter">
        <Search size={18} />
        <input bind:value={filter} placeholder={t('live.filter')} spellcheck="false" />
      </label>
      <p class="count">{tn('count.live', channels.length)}</p>
      <div
        class="scroller"
        bind:this={scroller}
        bind:clientHeight={viewH}
        onscroll={() => (scrollTop = scroller!.scrollTop)}
        role="listbox"
        tabindex="0"
        aria-label={t('nav.live')}
        aria-activedescendant={channels[cursor] ? `ch-${cursor}` : undefined}
        onkeydown={listKey}
      >
        {#if channels.length === 0}
          <p class="none">{t('live.noMatch', { q: filter })}</p>
        {/if}
        <div class="spacer" style="height:{channels.length * ROW}px">
          {#each visible as ch, i (ch.id)}
            {@const idx = first + i}
            <div
              id="ch-{idx}"
              class="ch"
              class:cursor={idx === cursor}
              class:on={current?.id === ch.id}
              style="top:{idx * ROW}px"
              role="option"
              tabindex="-1"
              aria-selected={current?.id === ch.id}
              onclick={() => {
                cursor = idx;
                play(ch);
              }}
              ondblclick={() => play(ch, true)}
              onkeydown={() => {}}
            >
              <span class="num">{ch.num}</span>
              <span class="logo"><Img src={ch.logo} title={itemName(ch)} fit="contain" monogram /></span>
              <span class="name">{itemName(ch)}</span>
              {#if app.favorites.has(ch.id)}<Star size={14} fill="currentColor" class="fav" />{/if}
            </div>
          {/each}
        </div>
      </div>
    </section>

    <section class="preview">
      <div class="screen">
        {#if app.playing && current && app.layout === 'mini'}
          <MiniPlayer />
        {:else}
          <div class="pick">
            <Tv size={40} strokeWidth={1.5} />
            <p>{t('live.pick')}</p>
            <span>{t('live.pickHint')}</span>
          </div>
        {/if}
      </div>

      {#if current}
        <div class="now-info">
          <div class="head">
            <div class="ident">
              <span class="badge">{current.num}</span>
              <div>
                <h2>{itemName(current)}</h2>
                <p class="group">{groupName(current.group)}</p>
              </div>
            </div>
            <div class="buttons">
              <button class="btn primary small" onclick={() => (app.layout = 'large')}>
                <Maximize2 size={16} />{t('live.big')}
              </button>
              <button
                class="round small"
                onclick={() => app.toggleFavorite(current)}
                aria-label={app.favorites.has(current.id) ? t('mylist.remove') : t('mylist.add')}
                title={app.favorites.has(current.id) ? t('mylist.remove') : t('mylist.add')}
              >
                {#if app.favorites.has(current.id)}<Check size={16} />{:else}<Plus size={16} />{/if}
              </button>
            </div>
          </div>

          <div class="epg">
            {#if !current.epg}
              <p class="muted">{t('live.noEpg')}</p>
            {:else if epgLoading && !epg}
              <p class="muted">{t('live.epgLoading')}</p>
            {:else if upcoming.length === 0}
              <p class="muted">{t('live.noEpg')}</p>
            {:else}
              {#each upcoming as e, i}
                {@const pr = progress(e)}
                <div class="prog" class:now={pr !== null}>
                  <span class="when">{pr !== null ? t('live.now') : i <= 1 ? t('live.next') : ''}</span>
                  <div class="what">
                    <p class="ptitle">{e.title}</p>
                    <p class="slot">{slot(e)}</p>
                    {#if pr !== null}
                      <div class="bar"><i style="width:{pr * 100}%"></i></div>
                      {#if e.description}<p class="desc">{e.description}</p>{/if}
                    {/if}
                  </div>
                </div>
              {/each}
            {/if}
          </div>
        </div>
      {/if}
    </section>
    {/if}
  </div>
{/if}

<style>
  .live-page {
    display: grid;
    grid-template-columns: minmax(220px, 270px) minmax(300px, 1fr) minmax(420px, 1.35fr);
    gap: 0;
    height: 100%;
    padding-top: var(--nav-h);
  }

  .cats {
    display: flex;
    flex-direction: column;
    min-height: 0;
    padding: 18px 0 0 var(--pad-x);
  }
  h1 {
    font-size: 1.6rem;
    font-weight: 750;
    letter-spacing: -0.02em;
    margin-bottom: 14px;
    padding-right: 12px;
  }
  .tabs {
    display: flex;
    gap: 4px;
    margin: -4px 12px 14px 0;
    padding: 3px;
    border-radius: var(--radius);
    background: #1f1f1f;
  }
  .tabs button {
    flex: 1;
    padding: 6px 10px;
    border-radius: 4px;
    font-size: 0.9rem;
    font-weight: 600;
    color: var(--text-2);
  }
  .tabs button:hover {
    color: #fff;
  }
  .tabs button.on {
    color: #fff;
    background: #333;
  }
  .guide-wrap {
    grid-column: 2 / 4;
    min-height: 0;
    min-width: 0;
  }
  .cat-list {
    flex: 1;
    overflow-y: auto;
    padding: 0 10px 24px 0;
  }
  .cat-list button {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 8px 10px;
    border-radius: var(--radius);
    color: var(--text-2);
    font-size: 0.93rem;
    text-align: left;
  }
  .cat-list button:hover {
    color: #fff;
    background: rgba(255, 255, 255, 0.06);
  }
  .cat-list button.on {
    color: #fff;
    font-weight: 700;
    background: rgba(255, 255, 255, 0.1);
    box-shadow: inset 3px 0 0 var(--accent);
  }
  .cat-list .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .n {
    font-size: 0.8rem;
    color: var(--text-3);
    font-variant-numeric: tabular-nums;
  }

  .channels {
    display: flex;
    flex-direction: column;
    min-height: 0;
    padding: 18px 12px 0;
    border-left: 1px solid rgba(255, 255, 255, 0.06);
    border-right: 1px solid rgba(255, 255, 255, 0.06);
  }
  .filter {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 42px;
    padding: 0 12px;
    border-radius: var(--radius);
    background: #262626;
    color: var(--text-2);
    border: 1px solid transparent;
  }
  .filter:focus-within {
    border-color: var(--accent-hi);
  }
  .filter input {
    flex: 1;
    border: 0;
    background: none;
    color: #fff;
    user-select: text;
  }
  .count {
    margin: 10px 4px 6px;
    font-size: 0.8rem;
    color: var(--text-3);
  }
  .scroller {
    flex: 1;
    overflow-y: auto;
    position: relative;
    border-radius: var(--radius);
  }
  .scroller:focus-visible {
    outline: none;
  }
  .scroller:focus-visible .ch.cursor {
    box-shadow: inset 0 0 0 2px var(--accent-hi);
  }
  .spacer {
    position: relative;
  }
  .none {
    padding: 20px 8px;
    color: var(--text-2);
  }
  .ch {
    position: absolute;
    left: 0;
    right: 0;
    height: 54px;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 12px 0 8px;
    border-radius: var(--radius);
    cursor: pointer;
    color: #e5e5e5;
  }
  .ch:hover {
    background: rgba(255, 255, 255, 0.06);
  }
  .ch.on {
    background: rgba(159, 69, 245, 0.18);
    color: #fff;
  }
  .ch.on .num {
    color: var(--accent-hi);
  }
  .num {
    width: 38px;
    text-align: right;
    font-size: 0.82rem;
    color: var(--text-3);
    font-variant-numeric: tabular-nums;
    flex: none;
  }
  .logo {
    width: 64px;
    height: 36px;
    border-radius: 3px;
    overflow: hidden;
    flex: none;
  }
  .logo :global(img) {
    padding: 4px 6px;
  }
  .logo :global(.fallback.mono) {
    font-size: 0.8rem;
    color: rgba(255, 255, 255, 0.4);
  }
  .ch .name {
    flex: 1;
    min-width: 0;
    font-size: 0.95rem;
    font-weight: 550;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .ch :global(.fav) {
    color: var(--accent-hi);
    flex: none;
  }

  .preview {
    display: flex;
    flex-direction: column;
    min-height: 0;
    overflow-y: auto;
    padding: 18px var(--pad-x) 24px 22px;
  }
  .screen {
    position: relative;
    aspect-ratio: 16 / 9;
    width: 100%;
    border-radius: var(--radius-lg);
    overflow: hidden;
    flex: none;
    box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.08);
  }
  .pick {
    position: absolute;
    inset: 0;
    display: grid;
    place-content: center;
    justify-items: center;
    gap: 10px;
    text-align: center;
    background: radial-gradient(70% 90% at 50% 0%, #262626, #181818);
    color: var(--text-3);
    padding: 20px;
  }
  .pick p {
    color: #fff;
    font-weight: 650;
    font-size: 1.1rem;
  }
  .pick span {
    font-size: 0.9rem;
  }

  .now-info {
    padding-top: 18px;
  }
  .head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
  }
  .ident {
    display: flex;
    align-items: center;
    gap: 14px;
    min-width: 0;
  }
  .badge {
    display: grid;
    place-items: center;
    min-width: 44px;
    height: 44px;
    padding: 0 8px;
    border-radius: var(--radius);
    background: #262626;
    font-weight: 750;
    font-variant-numeric: tabular-nums;
  }
  h2 {
    font-size: 1.45rem;
    font-weight: 750;
    letter-spacing: -0.015em;
    line-height: 1.15;
  }
  .group {
    color: var(--text-2);
    font-size: 0.92rem;
    margin-top: 2px;
  }
  .buttons {
    display: flex;
    gap: 10px;
    flex: none;
  }

  .epg {
    margin-top: 20px;
    display: grid;
    gap: 4px;
  }
  .muted {
    color: var(--text-3);
    font-size: 0.92rem;
  }
  .prog {
    display: grid;
    grid-template-columns: 76px 1fr;
    gap: 12px;
    padding: 10px 0;
    border-top: 1px solid rgba(255, 255, 255, 0.07);
  }
  .when {
    font-size: 0.85rem;
    font-weight: 700;
    color: var(--text-3);
    padding-top: 1px;
  }
  .prog.now .when {
    color: var(--accent-hi);
  }
  .ptitle {
    font-weight: 650;
  }
  .slot {
    font-size: 0.85rem;
    color: var(--text-3);
    font-variant-numeric: tabular-nums;
  }
  .bar {
    height: 3px;
    margin: 8px 0 2px;
    background: rgba(255, 255, 255, 0.15);
    max-width: 320px;
  }
  .bar i {
    display: block;
    height: 100%;
    background: var(--accent);
  }
  .desc {
    margin-top: 8px;
    font-size: 0.9rem;
    color: var(--text-2);
    display: -webkit-box;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  @media (max-width: 1200px) {
    .live-page {
      grid-template-columns: 200px minmax(280px, 1fr) minmax(360px, 1.2fr);
    }
  }
</style>
