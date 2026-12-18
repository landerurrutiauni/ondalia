<!-- Inicio: cartel principal y filas de todo lo que tiene la lista. -->
<script lang="ts">
  import type { Item, Kind } from '../lib/api';
  import { app, groupName, type Group } from '../lib/store.svelte';
  import { t } from '../lib/i18n.svelte';
  import Billboard from '../components/Billboard.svelte';
  import Row from '../components/Row.svelte';

  interface RowSpec {
    key: string;
    title: string;
    items: Item[];
    variant: 'poster' | 'channel';
    explore?: () => void;
  }

  function browse(kind: Kind, group: string) {
    app.go(kind === 'movie' ? 'movies' : 'series');
    app.category = { ...app.category, [kind]: group };
  }

  const lib = $derived(app.lib!);
  const hasVod = $derived(lib.byKind.movie.length + lib.byKind.series.length > 0);

  const rows = $derived.by(() => {
    const out: RowSpec[] = [];
    const favs = lib.items.filter((i) => app.favorites.has(i.id));
    const favVod = favs.filter((i) => i.kind !== 'live');
    const favLive = favs.filter((i) => i.kind === 'live');
    if (favVod.length) out.push({ key: 'fav', title: t('row.mylist'), items: favVod, variant: 'poster', explore: () => app.go('mylist') });
    if (favLive.length) out.push({ key: 'favlive', title: t('row.favChannels'), items: favLive, variant: 'channel' });

    if (!hasVod) {
      for (const g of lib.groups.live) {
        out.push({ key: `l:${g.name}`, title: groupName(g.name), items: g.items, variant: 'channel', explore: () => app.go('live') });
      }
      return out;
    }

    if (lib.byKind.live.length) {
      out.push({ key: 'live', title: t('row.live'), items: lib.byKind.live, variant: 'channel', explore: () => app.go('live') });
    }
    const movieNames = new Set(lib.groups.movie.map((g) => g.name));
    const m = lib.groups.movie;
    const s = lib.groups.series;
    const seriesTitle = (g: Group) =>
      movieNames.has(g.name) ? t('row.kindSeries', { name: groupName(g.name) }) : groupName(g.name);
    for (let i = 0; i < Math.max(m.length, s.length); i++) {
      if (m[i]) out.push({ key: `m:${m[i].name}`, title: groupName(m[i].name), items: m[i].items, variant: 'poster', explore: () => browse('movie', m[i].name) });
      if (s[i]) out.push({ key: `s:${s[i].name}`, title: seriesTitle(s[i]), items: s[i].items, variant: 'poster', explore: () => browse('series', s[i].name) });
    }
    return out;
  });
</script>

<Billboard kinds={hasVod ? ['movie', 'series'] : ['live']} />

<div class="rows">
  {#each rows as row (row.key)}
    <Row title={row.title} items={row.items} variant={row.variant} onexplore={row.explore} />
  {/each}
</div>

<style>
  .rows {
    position: relative;
    z-index: 2;
    padding-bottom: 60px;
  }
</style>
