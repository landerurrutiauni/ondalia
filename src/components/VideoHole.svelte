<!--
  Hueco transparente donde se ve el vídeo. VLC dibuja en una ventana nativa
  que está debajo de la página: este componente le dice dónde colocarse.
  Solo un hueco manda a la vez (el último que se activa).
-->
<script lang="ts" module>
  let owner = 0;
  let seq = 0;
</script>

<script lang="ts">
  import { onDestroy } from 'svelte';
  import { api } from '../lib/api';
  import { hole } from '../lib/hole.svelte';

  let { active = true, children }: { active?: boolean; children?: import('svelte').Snippet } =
    $props();
  const id = ++seq;
  let el: HTMLDivElement;
  let last = '';
  let raf = 0;

  function tick() {
    raf = requestAnimationFrame(tick);
    if (owner !== id || !el) return;
    const r = el.getBoundingClientRect();
    const k = window.devicePixelRatio || 1;
    const rect = {
      x: Math.round(r.left * k),
      y: Math.round(r.top * k),
      w: Math.round(r.width * k),
      h: Math.round(r.height * k),
    };
    const key = `${rect.x},${rect.y},${rect.w},${rect.h}`;
    if (key !== last) {
      last = key;
      const visible = rect.w > 0 && rect.h > 0;
      api.playerRect(visible ? rect : null);
      // El mismo rectángulo, en píxeles CSS, para que la página no pinte ahí.
      hole.rect = visible ? { x: rect.x / k, y: rect.y / k, w: rect.w / k, h: rect.h / k } : null;
    }
  }

  $effect(() => {
    if (active) {
      owner = id;
      last = '';
      raf = requestAnimationFrame(tick);
      return () => cancelAnimationFrame(raf);
    }
  });

  onDestroy(() => {
    cancelAnimationFrame(raf);
    if (owner === id) {
      owner = 0;
      api.playerRect(null);
      hole.rect = null;
    }
  });
</script>

<div class="hole" bind:this={el}>
  {@render children?.()}
</div>

<style>
  .hole {
    position: relative;
    width: 100%;
    height: 100%;
    background: transparent;
  }
</style>
