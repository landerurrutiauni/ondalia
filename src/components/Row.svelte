<!--
  Fila horizontal de tarjetas con flechas a los lados. No se monta hasta que
  está cerca de verse, para que las listas con cientos de categorías vayan
  fluidas.
-->
<script lang="ts">
  import ChevronLeft from '@lucide/svelte/icons/chevron-left';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import type { Item } from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import Card from './Card.svelte';

  let {
    title,
    items,
    variant = 'poster',
    onexplore,
    limit = 40,
    progress,
    note,
    onpick,
    onremove,
  }: {
    title: string;
    items: Item[];
    variant?: 'poster' | 'channel';
    onexplore?: () => void;
    limit?: number;
    /** Para «Seguir viendo»: lo visto, el texto y qué hacen clic y quitar. */
    progress?: (item: Item) => number | undefined;
    note?: (item: Item) => string | undefined;
    onpick?: (item: Item) => void;
    onremove?: (item: Item) => void;
  } = $props();

  let root: HTMLElement;
  let track = $state<HTMLDivElement>();
  let near = $state(false);
  let atStart = $state(true);
  let atEnd = $state(false);

  $effect(() => {
    const io = new IntersectionObserver(
      (entries) => {
        if (entries.some((e) => e.isIntersecting)) {
          near = true;
          io.disconnect();
        }
      },
      { rootMargin: '600px 0px' },
    );
    io.observe(root);
    return () => io.disconnect();
  });

  function update() {
    if (!track) return;
    atStart = track.scrollLeft < 8;
    atEnd = track.scrollLeft + track.clientWidth >= track.scrollWidth - 8;
  }

  $effect(() => {
    if (track) update();
  });

  function page(dir: number) {
    track?.scrollBy({ left: dir * track.clientWidth * 0.88, behavior: 'smooth' });
  }

  const shown = $derived(items.slice(0, limit));
</script>

<section class="row {variant}" bind:this={root}>
  <header>
    <h2>{title}</h2>
    {#if onexplore}
      <button class="explore" onclick={onexplore}>
        {t('row.exploreAll')}<ChevronRight size={16} />
      </button>
    {/if}
  </header>
  {#if near}
    <div class="wrap">
      <div class="track" bind:this={track} onscroll={update}>
        {#each shown as item (item.id)}
          <div class="cell">
            <Card
              {item}
              {variant}
              zap={variant === 'channel' ? items : undefined}
              progress={progress?.(item)}
              note={note?.(item)}
              onpick={onpick && (() => onpick(item))}
              onremove={onremove && (() => onremove(item))}
            />
          </div>
        {/each}
      </div>
      {#if !atStart}
        <button class="arrow left" onclick={() => page(-1)} aria-label={t('row.prev')}>
          <ChevronLeft size={34} />
        </button>
      {/if}
      {#if !atEnd}
        <button class="arrow right" onclick={() => page(1)} aria-label={t('row.next')}>
          <ChevronRight size={34} />
        </button>
      {/if}
    </div>
  {:else}
    <div class="placeholder"></div>
  {/if}
</section>

<style>
  .row {
    --n: 7;
    --gap: 8px;
    position: relative;
    margin: 0 0 1.6vw;
  }
  .row.channel {
    --n: 6;
  }
  @media (max-width: 1400px) {
    .row {
      --n: 6;
    }
    .row.channel {
      --n: 5;
    }
  }
  @media (max-width: 1100px) {
    .row {
      --n: 5;
    }
    .row.channel {
      --n: 4;
    }
  }

  header {
    display: flex;
    align-items: baseline;
    gap: 14px;
    padding: 0 var(--pad-x);
  }
  h2 {
    font-size: clamp(1.05rem, 1.35vw, 1.45rem);
    font-weight: 700;
    letter-spacing: -0.01em;
  }
  .explore {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    font-size: 0.88rem;
    font-weight: 600;
    color: var(--accent-hi);
    opacity: 0;
    transform: translateX(-6px);
    transition:
      opacity 0.2s,
      transform 0.2s;
  }
  .row:hover .explore,
  .explore:focus-visible {
    opacity: 1;
    transform: none;
  }

  .wrap {
    position: relative;
  }
  .track {
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: calc((100% - var(--pad-x) * 2 - (var(--n) - 1) * var(--gap)) / var(--n) - 0.4px);
    gap: var(--gap);
    overflow-x: auto;
    overflow-y: hidden;
    scrollbar-width: none;
    padding: 14px var(--pad-x) 34px;
    margin-bottom: -26px;
    scroll-padding: 0 var(--pad-x);
    scroll-snap-type: x proximity;
  }
  .track::-webkit-scrollbar {
    display: none;
  }
  .cell {
    scroll-snap-align: start;
  }
  /* Las tarjetas de los extremos crecen hacia dentro. */
  .cell:first-child :global(.card) {
    transform-origin: left center;
  }
  .cell:last-child :global(.card) {
    transform-origin: right center;
  }

  .arrow {
    position: absolute;
    top: 14px;
    bottom: 34px;
    width: calc(var(--pad-x) - 6px);
    display: grid;
    place-items: center;
    color: #fff;
    background: rgba(20, 20, 20, 0.6);
    opacity: 0;
    transition:
      opacity 0.2s,
      background-color 0.2s;
    z-index: 6;
  }
  .row.channel .arrow {
    bottom: 60px;
  }
  .arrow.left {
    left: 0;
    border-radius: 0 var(--radius) var(--radius) 0;
  }
  .arrow.right {
    right: 0;
    border-radius: var(--radius) 0 0 var(--radius);
  }
  .wrap:hover .arrow,
  .arrow:focus-visible {
    opacity: 1;
  }
  .arrow:hover {
    background: rgba(20, 20, 20, 0.85);
  }
  .arrow :global(svg) {
    transition: transform 0.15s;
  }
  .arrow:hover :global(svg) {
    transform: scale(1.2);
  }

  .placeholder {
    height: calc((100vw - var(--pad-x) * 2) / var(--n) * 1.5 + 48px);
  }
  .row.channel .placeholder {
    height: calc((100vw - var(--pad-x) * 2) / var(--n) * 0.5625 + 74px);
  }
</style>
