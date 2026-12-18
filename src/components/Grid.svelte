<!-- Rejilla de tarjetas que se va ampliando al bajar (listas de miles). -->
<script lang="ts">
  import type { Item } from '../lib/api';
  import Card from './Card.svelte';

  let { items, variant }: { items: Item[]; variant?: 'poster' | 'channel' } = $props();
  const kind = $derived(variant ?? (items[0]?.kind === 'live' ? 'channel' : 'poster'));

  const STEP = 60;
  let shown = $state(STEP);
  let sentinel: HTMLDivElement;

  $effect(() => {
    void items;
    shown = STEP;
  });

  $effect(() => {
    const io = new IntersectionObserver(
      (entries) => {
        if (entries.some((e) => e.isIntersecting)) shown += STEP;
      },
      { rootMargin: '900px 0px' },
    );
    io.observe(sentinel);
    return () => io.disconnect();
  });
</script>

<div class="grid {kind}">
  {#each items.slice(0, shown) as item (item.id)}
    <Card {item} variant={kind} zap={kind === 'channel' ? items : undefined} />
  {/each}
</div>
<div class="sentinel" bind:this={sentinel}></div>

<style>
  .grid {
    display: grid;
    gap: 34px 8px;
    grid-template-columns: repeat(auto-fill, minmax(168px, 1fr));
    padding: 0 var(--pad-x);
  }
  .grid.channel {
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 22px 8px;
  }
  .sentinel {
    height: 1px;
  }
</style>
