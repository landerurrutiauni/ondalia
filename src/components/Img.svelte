<!--
  Imagen de un canal o una carátula. Si no hay imagen, no carga o el usuario
  las ha desactivado, se muestra el título sobre un fondo neutro.
-->
<script lang="ts">
  import { app } from '../lib/store.svelte';

  let {
    src,
    title,
    fit = 'cover',
    lazy = true,
    big = false,
    monogram = false,
  }: {
    src?: string | null;
    title: string;
    fit?: 'cover' | 'contain';
    lazy?: boolean;
    big?: boolean;
    /** Sin imagen, iniciales en lugar del título (logos de canal). */
    monogram?: boolean;
  } = $props();

  const initials = $derived(
    title
      .replace(/[^\p{L}\p{N}\s]/gu, ' ')
      .split(/\s+/)
      .filter((w) => w && !/^(hd|fhd|uhd|4k|sd|tv|the|el|la|los|las|de|del)$/i.test(w))
      .slice(0, 2)
      .map((w) => w[0].toUpperCase())
      .join('') || title.slice(0, 2).toUpperCase(),
  );

  let failed = $state(false);
  let loaded = $state(false);
  $effect(() => {
    // Nueva imagen: vuelve a intentarlo.
    void src;
    failed = false;
    loaded = false;
  });
  const show = $derived(app.showLogos && !!src && !failed);
</script>

<div class="img {fit}" class:loaded class:big>
  {#if show}
    <img
      {src}
      alt=""
      loading={lazy ? 'lazy' : 'eager'}
      decoding="async"
      referrerpolicy="no-referrer"
      draggable="false"
      onload={() => (loaded = true)}
      onerror={() => (failed = true)}
    />
  {/if}
  {#if !show || !loaded}
    <span class="fallback" class:mono={monogram} aria-hidden={show || monogram}>{monogram ? initials : title}</span>
  {/if}
</div>

<style>
  .img {
    position: relative;
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: linear-gradient(160deg, #2b2b2b, #1b1b1b 70%);
  }
  .img.contain {
    background: radial-gradient(120% 120% at 50% 0%, #2d2d2d, #1a1a1a 70%);
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    opacity: 0;
    transition: opacity 0.25s ease;
  }
  .contain img {
    object-fit: contain;
    padding: 12% 14%;
  }
  .loaded img {
    opacity: 1;
  }
  .fallback {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: flex-end;
    padding: 10px 12px;
    font-weight: 750;
    font-size: 0.95rem;
    line-height: 1.15;
    letter-spacing: -0.01em;
    color: rgba(255, 255, 255, 0.86);
    overflow: hidden;
    word-break: break-word;
    text-wrap: balance;
  }
  .contain .fallback {
    align-items: center;
    justify-content: center;
    text-align: center;
    font-size: 1rem;
  }
  .fallback.mono {
    font-size: 2rem;
    font-weight: 800;
    letter-spacing: -0.02em;
    color: rgba(255, 255, 255, 0.28);
  }
  .big .fallback {
    font-size: clamp(1.4rem, 2.4vw, 2.2rem);
    padding: 22px 24px;
  }
</style>
