<!-- Resultados de búsqueda en toda la lista (nombre y categoría). -->
<script lang="ts">
  import { app, fold } from '../lib/store.svelte';
  import { t, tn } from '../lib/i18n.svelte';
  import Grid from '../components/Grid.svelte';
  import Empty from '../components/Empty.svelte';

  // Se espera un momento a que se deje de escribir.
  let query = $state(app.search.trim());
  $effect(() => {
    const q = app.search.trim();
    const id = setTimeout(() => (query = q), 140);
    return () => clearTimeout(id);
  });

  const results = $derived.by(() => {
    const lib = app.lib!;
    const words = fold(query).split(/\s+/).filter(Boolean);
    if (!words.length) return [];
    const out = [];
    for (let i = 0; i < lib.items.length; i++) {
      const k = lib.keys[i];
      if (words.every((w) => k.includes(w))) out.push(lib.items[i]);
    }
    return out;
  });
  const live = $derived(results.filter((i) => i.kind === 'live'));
  const vod = $derived(results.filter((i) => i.kind !== 'live'));
</script>

{#if query && results.length === 0}
  <Empty title={t('search.none', { q: query })} body={t('search.noneHint')} />
{:else if query}
  <div class="page">
    <h1>{t('search.resultsFor', { q: query })}</h1>
    {#if vod.length}
      <h2>{tn('count.titles', vod.length)}</h2>
      <Grid items={vod} variant="poster" />
    {/if}
    {#if live.length}
      <h2>{tn('count.live', live.length)}</h2>
      <Grid items={live} variant="channel" />
    {/if}
  </div>
{/if}

<style>
  .page {
    padding: calc(var(--nav-h) + 16px) 0 60px;
  }
  h1 {
    padding: 0 var(--pad-x);
    font-size: 1.5rem;
    font-weight: 700;
    color: var(--text-2);
  }
  h2 {
    padding: 26px var(--pad-x) 14px;
    font-size: 1.05rem;
    font-weight: 650;
    color: var(--text-2);
  }
</style>
