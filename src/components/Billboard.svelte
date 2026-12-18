<!--
  Cartel principal de cada sección: un título destacado a toda anchura con su
  imagen de fondo, la sinopsis y los botones Reproducir / Más información.
-->
<script lang="ts">
  import Play from '@lucide/svelte/icons/play';
  import Info from '@lucide/svelte/icons/info';
  import { api, type Item, type Kind, type VodInfo } from '../lib/api';
  import { app, groupName, itemName } from '../lib/store.svelte';
  import { t } from '../lib/i18n.svelte';
  import Img from './Img.svelte';
  import Logo from './Logo.svelte';

  let { kinds, title }: { kinds: Kind[]; title?: string } = $props();

  function pick(pool: Item[]): Item | null {
    return pool.length ? pool[Math.floor(Math.random() * pool.length)] : null;
  }

  const featured = $derived.by(() => {
    const lib = app.lib;
    if (!lib) return null;
    const all = kinds.flatMap((k) => lib.byKind[k]);
    if (!app.showLogos) return pick(all.filter((i) => i.plot)) ?? pick(all);
    return (
      pick(all.filter((i) => i.backdrop)) ??
      pick(all.filter((i) => i.logo && i.kind !== 'live' && i.plot)) ??
      pick(all.filter((i) => i.logo)) ??
      pick(all)
    );
  });

  // Las listas de películas de Xtream no traen fondo ni sinopsis: se piden
  // aparte, como hace la ficha, para que el cartel luzca igual que en Series.
  let extra = $state<VodInfo | null>(null);
  let loading = $state(false);
  $effect(() => {
    const it = featured;
    extra = null;
    loading = false;
    if (!it || it.kind !== 'movie' || (it.backdrop && it.plot) || app.activeSource?.kind !== 'xtream') return;
    let alive = true;
    loading = true;
    api
      .vodInfo(it.id)
      .then((v) => alive && (extra = v))
      .catch(() => {})
      .finally(() => alive && (loading = false));
    return () => (alive = false);
  });
  const backdrop = $derived(featured?.backdrop || extra?.backdrop || null);
  const plot = $derived(featured?.plot || extra?.plot || '');

  const style = $derived(
    backdrop && app.showLogos
      ? 'backdrop'
      : featured?.logo && app.showLogos
        ? featured.kind === 'live'
          ? 'channel'
          : 'poster'
        : 'plain',
  );
</script>

{#if featured}
  {@const name = itemName(featured)}
  <section class="billboard {style}">
    <div class="media" aria-hidden="true">
      {#if style === 'backdrop'}
        <Img src={backdrop} title="" lazy={false} />
      {:else if style === 'poster'}
        <img class="blur" src={featured.logo} alt="" referrerpolicy="no-referrer" />
      {:else}
        <div class="glow"></div>
      {/if}
    </div>
    <div class="shade"></div>

    {#if title}
      <h1 class="page-title">{title}</h1>
    {/if}

    <div class="content">
      {#if style === 'channel'}
        <div class="channel-logo"><Img src={featured.logo} title={name} fit="contain" lazy={false} /></div>
      {/if}
      <h2 class="title">{name}</h2>
      <p class="meta">
        {#if featured.kind === 'live'}
          <span class="live"><i></i>{t('live')}</span>
          <span>{groupName(featured.group)}</span>
        {:else}
          {#if featured.rating}<span class="rating">★ {featured.rating}</span>{/if}
          {#if featured.year}<span>{featured.year}</span>{/if}
          <span>{featured.genre || extra?.genre || groupName(featured.group)}</span>
        {/if}
      </p>
      {#if plot}
        <p class="plot">{plot}</p>
      {/if}
      <div class="actions">
        <button class="btn primary" onclick={() => app.playItem(featured)}>
          <Play size={24} fill="currentColor" strokeWidth={0} />
          {featured.kind === 'live' ? t('watchLive') : t('play')}
        </button>
        {#if featured.kind !== 'live'}
          <button class="btn secondary" onclick={() => (app.detail = featured)}>
            <Info size={22} />
            {t('moreInfo')}
          </button>
        {/if}
      </div>
    </div>

    {#if style === 'poster' && !loading}
      <div class="cover"><Img src={featured.logo} title={name} lazy={false} /></div>
    {/if}
    {#if style === 'plain'}
      <div class="mark" aria-hidden="true"><Logo size={260} wordmark={false} /></div>
    {/if}
  </section>
{:else if title}
  <h1 class="page-title alone">{title}</h1>
{/if}

<style>
  .billboard {
    position: relative;
    height: min(82vh, 52vw);
    min-height: 460px;
    margin-bottom: -6vw;
    overflow: hidden;
  }
  .billboard.plain,
  .billboard.channel {
    height: min(62vh, 40vw);
    margin-bottom: -2vw;
  }

  .media {
    position: absolute;
    inset: 0;
  }
  .media :global(.img) {
    background: none;
  }
  .blur {
    width: 100%;
    height: 100%;
    object-fit: cover;
    filter: blur(48px) saturate(1.3) brightness(0.55);
    transform: scale(1.2);
  }
  .glow {
    position: absolute;
    inset: 0;
    background:
      radial-gradient(40% 60% at 78% 40%, rgba(159, 69, 245, 0.32), transparent 70%),
      radial-gradient(30% 40% at 85% 25%, rgba(255, 255, 255, 0.07), transparent 70%);
  }
  .shade {
    position: absolute;
    inset: 0;
    /* El fundido inferior va encima del oscurecido lateral: así el borde
       de abajo acaba exactamente en el color de la página. */
    background:
      linear-gradient(to bottom, rgba(0, 0, 0, 0.45) 0%, transparent 18%, transparent 58%, var(--bg) 100%),
      linear-gradient(77deg, rgba(0, 0, 0, 0.78) 0%, rgba(0, 0, 0, 0.35) 38%, transparent 70%);
  }

  .page-title {
    position: absolute;
    top: calc(var(--nav-h) + 6px);
    left: var(--pad-x);
    font-size: clamp(1.6rem, 2.4vw, 2.4rem);
    font-weight: 750;
    letter-spacing: -0.02em;
    z-index: 2;
  }
  .page-title.alone {
    position: static;
    padding: calc(var(--nav-h) + 16px) var(--pad-x) 24px;
  }

  .content {
    position: absolute;
    left: var(--pad-x);
    bottom: 32%;
    width: min(40%, 620px);
    z-index: 2;
  }
  .plain .content,
  .channel .content {
    bottom: 24%;
    width: min(52%, 700px);
  }
  .channel-logo {
    width: 180px;
    aspect-ratio: 16 / 9;
    border-radius: var(--radius-lg);
    overflow: hidden;
    margin-bottom: 20px;
    box-shadow: 0 10px 30px rgba(0, 0, 0, 0.5);
  }
  .title {
    font-size: clamp(2.2rem, 4.6vw, 4.6rem);
    line-height: 0.98;
    font-weight: 820;
    letter-spacing: -0.035em;
    text-wrap: balance;
    text-shadow: 0 2px 24px rgba(0, 0, 0, 0.45);
    display: -webkit-box;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .meta {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 16px;
    margin-top: 16px;
    font-size: 1.02rem;
    color: #e5e5e5;
    font-weight: 500;
  }
  .rating {
    color: #fff;
    font-weight: 700;
  }
  .live {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    font-weight: 700;
    color: #fff;
  }
  .live i {
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--live);
    box-shadow: 0 0 0 4px rgba(255, 92, 97, 0.25);
  }
  .plot {
    margin-top: 14px;
    font-size: clamp(0.98rem, 1.15vw, 1.2rem);
    line-height: 1.4;
    color: #eaeaea;
    text-shadow: 0 1px 8px rgba(0, 0, 0, 0.6);
    display: -webkit-box;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .actions {
    display: flex;
    gap: 12px;
    margin-top: 24px;
  }

  /* La portada a la derecha del cartel. No puede llamarse .poster: esa es
     también la clase del propio cartel en su variante sin fondo. */
  .cover {
    position: absolute;
    right: calc(var(--pad-x) + 4vw);
    top: 50%;
    transform: translateY(-58%);
    width: min(22vw, 300px);
    aspect-ratio: 2 / 3;
    border-radius: var(--radius-lg);
    overflow: hidden;
    box-shadow: 0 30px 70px rgba(0, 0, 0, 0.65);
    z-index: 1;
  }
  .mark {
    position: absolute;
    right: 9vw;
    top: 50%;
    transform: translateY(-50%);
    opacity: 0.9;
  }
</style>
