<!-- Mi lista: favoritos de la lista activa. -->
<script lang="ts">
  import { app } from '../lib/store.svelte';
  import { t, tn } from '../lib/i18n.svelte';
  import Grid from '../components/Grid.svelte';
  import Empty from '../components/Empty.svelte';

  const favs = $derived(app.lib!.items.filter((i) => app.favorites.has(i.id)));
  const live = $derived(favs.filter((i) => i.kind === 'live'));
  const vod = $derived(favs.filter((i) => i.kind !== 'live'));
</script>

{#if favs.length === 0}
  <Empty title={t('mylist.empty')} body={t('mylist.emptyHint')} />
{:else}
  <div class="page">
    <h1>{t('nav.mylist')}</h1>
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
    font-size: clamp(1.6rem, 2.4vw, 2.4rem);
    font-weight: 750;
    letter-spacing: -0.02em;
  }
  h2 {
    padding: 28px var(--pad-x) 14px;
    font-size: 1.05rem;
    font-weight: 650;
    color: var(--text-2);
  }
</style>
