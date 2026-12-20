<!--
  Tarjeta de la biblioteca: carátula vertical (películas y series) o
  rectángulo con el logo (canales). Al pasar el ratón crece y enseña el
  título y los botones.
-->
<script lang="ts">
  import Play from '@lucide/svelte/icons/play';
  import Plus from '@lucide/svelte/icons/plus';
  import Check from '@lucide/svelte/icons/check';
  import X from '@lucide/svelte/icons/x';
  import type { Item } from '../lib/api';
  import { app, itemName } from '../lib/store.svelte';
  import { t } from '../lib/i18n.svelte';
  import Img from './Img.svelte';

  let {
    item,
    variant = item.kind === 'live' ? 'channel' : 'poster',
    zap,
    progress,
    note,
    onpick,
    onremove,
  }: {
    item: Item;
    variant?: 'poster' | 'channel';
    zap?: Item[];
    /** Cuánto se ha visto (0 a 1): barra bajo la carátula. */
    progress?: number;
    /** Texto bajo el título («T1:E3 · Quedan 20 min»). */
    note?: string;
    /** Qué hace un clic en la carátula (por defecto, abrir la ficha). */
    onpick?: () => void;
    /** Botón de quitar (en «Seguir viendo»). */
    onremove?: () => void;
  } = $props();

  const name = $derived(itemName(item));
  const fav = $derived(app.favorites.has(item.id));
  const playingNow = $derived(app.playing?.item.id === item.id);
</script>

<div class="card {variant}" class:playing={playingNow}>
  <button class="hit" onclick={() => (onpick ? onpick() : app.open(item, zap))} aria-label={note ? `${name}, ${note}` : name}>
    <div class="art">
      <Img src={item.logo} title={name} fit={variant === 'channel' ? 'contain' : 'cover'} monogram={variant === 'channel'} />
      {#if progress != null}
        <span class="progress"><i style="width:{Math.max(3, progress * 100)}%"></i></span>
      {/if}
    </div>
  </button>
  <div class="info" aria-hidden="true">
    <div class="actions">
      <button class="go" tabindex="-1" onclick={() => app.playItem(item)}>
        <Play size={16} fill="currentColor" strokeWidth={0} />
      </button>
      <button
        class="round small"
        tabindex="-1"
        title={fav ? t('mylist.remove') : t('mylist.add')}
        onclick={() => app.toggleFavorite(item)}
      >
        {#if fav}<Check size={16} />{:else}<Plus size={16} />{/if}
      </button>
      {#if onremove}
        <button class="round small" tabindex="-1" title={t('continue.remove')} onclick={onremove}>
          <X size={16} />
        </button>
      {/if}
    </div>
    <p class="name">{name}</p>
    {#if note}
      <p class="meta">{note}</p>
    {:else if item.kind === 'live'}
      <p class="meta">{item.num}</p>
    {:else if item.rating || item.year}
      <p class="meta">
        {#if item.rating}<span class="rating">★ {item.rating}</span>{/if}
        {#if item.year}<span>{item.year}</span>{/if}
      </p>
    {/if}
  </div>
  {#if variant === 'channel'}
    <p class="caption">{name}</p>
  {/if}
</div>

<style>
  .card {
    position: relative;
    width: 100%;
    transition:
      transform 0.22s var(--ease),
      z-index 0s 0.22s;
    z-index: 0;
  }
  .hit {
    display: block;
    width: 100%;
    border-radius: var(--radius);
    overflow: hidden;
  }
  .art {
    width: 100%;
    background: #222;
  }
  .art {
    position: relative;
  }
  .poster .art {
    aspect-ratio: 2 / 3;
  }
  .progress {
    position: absolute;
    left: 8px;
    right: 8px;
    bottom: 8px;
    height: 4px;
    border-radius: 2px;
    background: rgba(255, 255, 255, 0.3);
    overflow: hidden;
  }
  .progress i {
    display: block;
    height: 100%;
    background: var(--accent);
  }
  /* Al pasar el ratón la barra deja sitio a la información. */
  .card:hover .progress,
  .card:focus-within .progress {
    opacity: 0;
  }
  .channel .art {
    aspect-ratio: 16 / 9;
  }
  .caption {
    margin-top: 8px;
    font-size: 0.88rem;
    color: var(--text-2);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .info {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    padding: 34px 10px 10px;
    border-radius: 0 0 var(--radius) var(--radius);
    background: linear-gradient(to top, rgba(10, 10, 10, 0.96) 35%, rgba(10, 10, 10, 0));
    opacity: 0;
    pointer-events: none;
    transition: opacity 0.18s ease;
  }
  .channel .info {
    bottom: auto;
    top: 0;
    aspect-ratio: 16 / 9;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    border-radius: var(--radius);
  }
  .actions {
    display: flex;
    gap: 6px;
    margin-bottom: 8px;
  }
  .go {
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    border-radius: 50%;
    background: #fff;
    color: #000;
    padding-left: 2px;
  }
  .go:hover {
    background: rgba(255, 255, 255, 0.8);
  }
  .name {
    font-weight: 700;
    font-size: 0.9rem;
    line-height: 1.2;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .meta {
    display: flex;
    gap: 10px;
    margin-top: 4px;
    font-size: 0.8rem;
    color: var(--text-2);
  }
  .rating {
    color: #fff;
    font-weight: 600;
  }

  /* Crece al pasar el ratón, con un poco de retraso como en las plataformas. */
  .card:hover,
  .card:focus-within {
    transform: scale(1.1);
    z-index: 5;
    transition:
      transform 0.25s var(--ease) 0.15s,
      z-index 0s;
  }
  .card:hover .hit,
  .card:focus-within .hit {
    box-shadow: 0 14px 32px rgba(0, 0, 0, 0.7);
  }
  .card:hover .info,
  .card:focus-within .info {
    opacity: 1;
    transition-delay: 0.15s;
  }
  /* El resto de la tarjeta sigue abriendo la ficha; solo los botones se pulsan aparte. */
  .card:hover .actions button {
    pointer-events: auto;
  }
  .hit:focus-visible {
    outline-offset: 3px;
  }

  .playing .hit {
    box-shadow: 0 0 0 2px var(--accent-hi);
  }
</style>
