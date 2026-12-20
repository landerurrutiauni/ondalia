<!--
  Ficha de una película o serie: imagen grande, sinopsis, reparto y, en las
  series, temporadas y episodios.
-->
<script lang="ts">
  import Play from '@lucide/svelte/icons/play';
  import Plus from '@lucide/svelte/icons/plus';
  import Check from '@lucide/svelte/icons/check';
  import RotateCcw from '@lucide/svelte/icons/rotate-ccw';
  import { api, errorText, type Item, type Season, type VodInfo } from '../lib/api';
  import { app, groupName, itemName, minutesLeft } from '../lib/store.svelte';
  import { t, tn } from '../lib/i18n.svelte';
  import Modal from './Modal.svelte';
  import Img from './Img.svelte';
  import Spinner from '../player/Spinner.svelte';

  let { item }: { item: Item } = $props();

  const name = $derived(itemName(item));
  const fav = $derived(app.favorites.has(item.id));
  const xtream = $derived(app.activeSource?.kind === 'xtream');

  let info = $state<VodInfo | null>(null);
  let seasons = $state<Season[] | null>(null);
  let seasonIdx = $state(0);
  let error = $state<string | null>(null);

  $effect(() => {
    const it = item;
    info = null;
    seasons = null;
    error = null;
    seasonIdx = 0;
    let alive = true;
    if (it.episodes) {
      api
        .seriesInfo(it.id)
        .then((s) => {
          if (!alive) return;
          seasons = s;
          // Se abre en la temporada por la que se va.
          seasonIdx = app.seriesTarget(it, s)?.season ?? Math.max(0, s.findIndex((x) => x.episodes.length > 0));
        })
        .catch((e) => alive && (error = errorText(e)));
    } else if (it.kind === 'movie' && xtream) {
      api
        .vodInfo(it.id)
        .then((v) => {
          app.notePeople(it.id, { cast: v.cast ?? undefined, director: v.director ?? undefined });
          if (alive) info = v;
        })
        .catch(() => {});
    }
    return () => (alive = false);
  });

  const backdrop = $derived(info?.backdrop || item.backdrop || null);
  const plot = $derived(info?.plot || item.plot || '');
  const rating = $derived(info?.rating || item.rating);
  const year = $derived(info?.year || item.year);
  const genre = $derived(info?.genre || item.genre);
  // Cada nombre lleva a las películas o series en las que sale.
  const split = (s: string | null | undefined) => [
    ...new Set(
      (s ?? '')
        .split(/[,;|]+/)
        .map((n) => n.trim())
        .filter((n) => n.length > 1),
    ),
  ];
  const cast = $derived(split(info?.cast || item.cast));
  const director = $derived(split(info?.director || item.director));
  const personKind = $derived(item.kind === 'series' ? 'series' : 'movie');
  const season = $derived(seasons?.[seasonIdx] ?? null);

  // ---- por dónde se va ---------------------------------------------------
  // Película: la entrada guardada. Serie: el episodio que toca (el que se
  // dejó a medias, el siguiente al último visto o el primero).
  const target = $derived(item.episodes && seasons ? app.seriesTarget(item, seasons) : null);
  const current = $derived(
    item.episodes ? (target ? app.entry(item.id, target.season, target.episode) : undefined) : app.entry(item.id),
  );
  const resumeMs = $derived(app.resumeAt(current));
  function code(season: number, episode: number): string {
    const s = seasons![season];
    return t('player.episodeShort', { s: s.number || season + 1, e: s.episodes[episode]?.num || episode + 1 });
  }
  const playLabel = $derived.by(() => {
    if (!item.episodes) return resumeMs != null ? t('detail.resume') : t('play');
    if (!target) return t('play');
    const c = code(target.season, target.episode);
    if (resumeMs != null) return t('detail.resumeEp', { code: c });
    return app.lastEpisode(item.id) ? t('detail.playEp', { code: c }) : t('play');
  });

  function playMain(fromStart = false) {
    if (item.episodes) {
      if (seasons && target) app.play(item, { layout: 'large', seasons, ...target, fromStart });
    } else {
      app.play(item, { layout: 'large', fromStart });
    }
  }

  function seasonLabel(s: Season, i: number): string {
    return s.number ? t('detail.season', { n: s.number }) : seasons!.length > 1 ? t('detail.season', { n: i + 1 }) : t('detail.episodes');
  }
</script>

{#snippet people(names: string[])}
  {#each names as n, i (n)}{#if i > 0}, {/if}<button class="person" onclick={() => app.showPerson(personKind, n)} title={t('detail.morePerson', { name: n })}>{n}</button>{/each}
{/snippet}

<Modal onclose={() => (app.detail = null)} label={name} width={900} flush>
  <div class="hero" class:poster-only={!backdrop && !!item.logo && app.showLogos} class:bare={!backdrop && !(item.logo && app.showLogos)}>
    {#if backdrop}
      <Img src={backdrop} title="" lazy={false} />
    {:else if item.logo && app.showLogos}
      <img class="blur" src={item.logo} alt="" referrerpolicy="no-referrer" />
      <div class="poster"><Img src={item.logo} title={name} lazy={false} /></div>
    {/if}
    <div class="shade"></div>
    <div class="hero-content">
      <h2>{name}</h2>
      <div class="actions">
        <button class="btn primary" onclick={() => playMain()} disabled={!!item.episodes && !target}>
          <Play size={24} fill="currentColor" strokeWidth={0} />{playLabel}
        </button>
        {#if resumeMs != null}
          <button class="btn secondary" onclick={() => playMain(true)}>
            <RotateCcw size={20} />{t('detail.fromStart')}
          </button>
        {/if}
        <button class="round" onclick={() => app.toggleFavorite(item)} aria-label={fav ? t('mylist.remove') : t('mylist.add')} title={fav ? t('mylist.remove') : t('mylist.add')}>
          {#if fav}<Check size={22} />{:else}<Plus size={22} />{/if}
        </button>
      </div>
      {#if resumeMs != null && current && current.len > 0}
        <div class="resume">
          <span class="bar"><i style="width:{(current.pos / current.len) * 100}%"></i></span>
          <span>{t('continue.left', { n: minutesLeft(current) })}</span>
        </div>
      {/if}
    </div>
  </div>

  <div class="body">
    <div class="cols">
      <div class="main">
        <p class="meta">
          {#if rating}<span class="rating" aria-label={t('detail.rating', { r: rating })}>★ {rating}</span>{/if}
          {#if year}<span>{year}</span>{/if}
          {#if info?.duration}<span>{info.duration}</span>{/if}
          {#if seasons}<span>{tn('count.episodes', seasons.reduce((n, s) => n + s.episodes.length, 0))}</span>{/if}
        </p>
        {#if plot}<p class="plot">{plot}</p>{/if}
      </div>
      <dl class="side">
        {#if cast.length}
          <div><dt>{t('detail.cast')}</dt><dd>{@render people(cast)}</dd></div>
        {/if}
        {#if director.length}
          <div><dt>{t('detail.director')}</dt><dd>{@render people(director)}</dd></div>
        {/if}
        {#if genre}<div><dt>{t('detail.genre')}</dt><dd>{genre}</dd></div>{/if}
        <div><dt>{t('detail.category')}</dt><dd>{groupName(item.group)}</dd></div>
      </dl>
    </div>

    {#if item.episodes}
      <section class="episodes">
        <header>
          <h3>{t('detail.episodes')}</h3>
          {#if seasons && seasons.length > 1}
            <select bind:value={seasonIdx} aria-label={t('detail.episodes')}>
              {#each seasons as s, i}
                <option value={i}>{seasonLabel(s, i)}</option>
              {/each}
            </select>
          {:else if season}
            <span class="season-name">{seasonLabel(season, 0)}</span>
          {/if}
        </header>
        {#if error}
          <p class="error-text">{error}</p>
        {:else if !seasons}
          <div class="loading"><Spinner size={32} /><span>{t('detail.loadingEpisodes')}</span></div>
        {:else if season}
          <ol>
            {#each season.episodes as ep, i}
              {@const seen = app.entry(item.id, seasonIdx, i)}
              <li>
                <button class="ep" onclick={() => app.play(item, { layout: 'large', seasons: seasons!, season: seasonIdx, episode: i })}>
                  <span class="idx">{ep.num || i + 1}</span>
                  <span class="thumb">
                    <Img src={ep.image || backdrop || item.logo} title="" />
                    <span class="play-ico"><Play size={22} fill="currentColor" strokeWidth={0} /></span>
                    {#if seen && !seen.done && seen.len > 0}
                      <span class="ep-bar"><i style="width:{Math.max(3, (seen.pos / seen.len) * 100)}%"></i></span>
                    {/if}
                  </span>
                  <span class="ep-text">
                    <span class="ep-head">
                      <strong>{ep.title || t('detail.episode', { n: ep.num || i + 1 })}</strong>
                      {#if seen?.done}
                        <span class="watched"><Check size={14} strokeWidth={3} />{t('detail.watched')}</span>
                      {:else if ep.duration}<span class="dur">{ep.duration}</span>{/if}
                    </span>
                    {#if ep.plot}<span class="ep-plot">{ep.plot}</span>{/if}
                  </span>
                </button>
              </li>
            {/each}
          </ol>
        {/if}
      </section>
    {/if}
  </div>
</Modal>

<style>
  .hero {
    position: relative;
    aspect-ratio: 16 / 9;
    max-height: 56vh;
    width: 100%;
    overflow: hidden;
    background: #111;
  }
  .hero.poster-only {
    aspect-ratio: auto;
    height: 380px;
  }
  .hero.bare {
    aspect-ratio: auto;
    height: 250px;
    background:
      radial-gradient(60% 90% at 85% 10%, rgba(159, 69, 245, 0.3), transparent 70%),
      #141414;
  }
  .blur {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: blur(40px) saturate(1.3) brightness(0.5);
    transform: scale(1.25);
  }
  .poster {
    position: absolute;
    right: 48px;
    top: 36px;
    width: 190px;
    aspect-ratio: 2 / 3;
    border-radius: var(--radius-lg);
    overflow: hidden;
    box-shadow: 0 20px 50px rgba(0, 0, 0, 0.6);
  }
  .shade {
    position: absolute;
    inset: 0;
    background:
      linear-gradient(to top, var(--surface) 0%, rgba(24, 24, 24, 0.6) 30%, transparent 62%),
      linear-gradient(80deg, rgba(0, 0, 0, 0.55), transparent 55%);
  }
  .hero-content {
    position: absolute;
    left: 44px;
    right: 260px;
    bottom: 36px;
  }
  .hero:not(.poster-only) .hero-content,
  .hero.bare .hero-content {
    right: 44px;
  }
  h2 {
    font-size: clamp(1.9rem, 3.4vw, 3rem);
    font-weight: 820;
    line-height: 1;
    letter-spacing: -0.03em;
    text-wrap: balance;
    text-shadow: 0 2px 20px rgba(0, 0, 0, 0.5);
    max-width: 640px;
  }
  .actions {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: 22px;
  }
  .resume {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-top: 14px;
    font-size: 0.9rem;
    color: var(--text-2);
  }
  .resume .bar,
  .ep-bar {
    height: 4px;
    border-radius: 2px;
    background: rgba(255, 255, 255, 0.3);
    overflow: hidden;
  }
  .resume .bar {
    width: 220px;
  }
  .resume i,
  .ep-bar i {
    display: block;
    height: 100%;
    background: var(--accent);
  }
  .ep-bar {
    position: absolute;
    left: 6px;
    right: 6px;
    bottom: 6px;
  }
  .watched {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    flex: none;
    font-size: 0.85rem;
    font-weight: 650;
    color: var(--ok);
  }

  .body {
    padding: 6px 44px 40px;
  }
  .cols {
    display: grid;
    grid-template-columns: minmax(0, 2fr) minmax(0, 1fr);
    gap: 32px;
  }
  .meta {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 16px;
    color: var(--text-2);
    font-weight: 500;
  }
  .rating {
    color: var(--ok);
    font-weight: 700;
  }
  .plot {
    margin-top: 14px;
    font-size: 1.02rem;
    line-height: 1.55;
    color: #e8e8e8;
    user-select: text;
    max-width: 68ch;
  }
  .side {
    margin: 0;
    display: grid;
    gap: 10px;
    align-content: start;
    font-size: 0.9rem;
  }
  .side div {
    line-height: 1.4;
  }
  dt {
    display: inline;
    color: var(--text-3);
  }
  dt::after {
    content: ': ';
  }
  dd {
    display: inline;
    margin: 0;
    color: #ddd;
  }

  .person {
    color: inherit;
    font: inherit;
    text-align: left;
  }
  .person:hover,
  .person:focus-visible {
    color: #fff;
    text-decoration: underline;
    outline: none;
  }

  .episodes {
    margin-top: 34px;
  }
  .episodes header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    margin-bottom: 14px;
  }
  h3 {
    font-size: 1.45rem;
    font-weight: 750;
  }
  select {
    height: 40px;
    padding: 0 14px;
    background: #242424;
    border: 1px solid #4d4d4d;
    border-radius: var(--radius);
    font-size: 1rem;
    font-weight: 650;
  }
  .season-name {
    color: var(--text-2);
    font-weight: 600;
  }
  .loading {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 20px 0;
    color: var(--text-2);
  }
  ol {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    border-bottom: 1px solid #404040;
  }
  li:first-child .ep {
    border-radius: var(--radius) var(--radius) 0 0;
  }
  .ep {
    display: grid;
    grid-template-columns: 44px 150px 1fr;
    align-items: center;
    gap: 18px;
    width: 100%;
    padding: 18px 16px 18px 8px;
    text-align: left;
    border-radius: var(--radius);
  }
  .ep:hover,
  .ep:focus-visible {
    background: #2a2a2a;
  }
  .idx {
    font-size: 1.5rem;
    font-weight: 700;
    color: #d2d2d2;
    text-align: center;
  }
  .thumb {
    position: relative;
    aspect-ratio: 16 / 9;
    border-radius: var(--radius);
    overflow: hidden;
  }
  .play-ico {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    background: rgba(0, 0, 0, 0.35);
    opacity: 0;
    transition: opacity 0.15s;
  }
  .ep:hover .play-ico,
  .ep:focus-visible .play-ico {
    opacity: 1;
  }
  .ep-text {
    display: grid;
    gap: 6px;
    min-width: 0;
  }
  .ep-head {
    display: flex;
    justify-content: space-between;
    gap: 14px;
  }
  .ep-head strong {
    font-weight: 700;
  }
  .dur {
    color: var(--text-2);
    flex: none;
    font-variant-numeric: tabular-nums;
  }
  .ep-plot {
    font-size: 0.9rem;
    color: var(--text-2);
    line-height: 1.45;
    display: -webkit-box;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
</style>
