<!-- Inicio: cartel principal y filas de todo lo que tiene la lista. -->
<script lang="ts">
  import type { HistoryEntry, Item, Kind } from '../lib/api';
  import { app, episodeCode, groupName, minutesLeft, type Group } from '../lib/store.svelte';
  import { t } from '../lib/i18n.svelte';
  import Billboard from '../components/Billboard.svelte';
  import Row from '../components/Row.svelte';

  interface RowSpec {
    key: string;
    title: string;
    items: Item[];
    variant: 'poster' | 'channel';
    explore?: () => void;
    progress?: (item: Item) => number | undefined;
    note?: (item: Item) => string | undefined;
    onpick?: (item: Item) => void;
    onremove?: (item: Item) => void;
  }

  function browse(kind: Kind, group: string) {
    app.go(kind === 'movie' ? 'movies' : 'series');
    app.category = { ...app.category, [kind]: group };
  }

  const lib = $derived(app.lib!);
  const hasVod = $derived(lib.byKind.movie.length + lib.byKind.series.length > 0);

  /** «T1:E3 · Quedan 20 min», o el episodio siguiente si el último se acabó. */
  function continueNote(e: HistoryEntry): string {
    const code = episodeCode(e.label);
    if (e.done) return t('continue.next');
    const left = t('continue.left', { n: minutesLeft(e) });
    return code ? `${code} · ${left}` : left;
  }

  const rows = $derived.by(() => {
    const out: RowSpec[] = [];
    const cont = app.continueWatching;
    if (cont.length) {
      const byItem = new Map(cont.map((c) => [c.item.id, c.entry]));
      out.push({
        key: 'continue',
        title: t('row.continue'),
        items: cont.map((c) => c.item),
        variant: 'poster',
        progress: (it) => {
          const e = byItem.get(it.id);
          return e && !e.done && e.len > 0 ? e.pos / e.len : undefined;
        },
        note: (it) => {
          const e = byItem.get(it.id);
          return e ? continueNote(e) : undefined;
        },
        onpick: (it) => app.resume(it),
        onremove: (it) => {
          app.forget(it);
          app.toast(t('continue.removed'));
        },
      });
    }
    const favs = lib.items.filter((i) => app.favorites.has(i.id));
    const favVod = favs.filter((i) => i.kind !== 'live');
    const favLive = favs.filter((i) => i.kind === 'live');
    if (favVod.length) out.push({ key: 'fav', title: t('row.mylist'), items: favVod, variant: 'poster', explore: () => app.go('mylist') });
    if (favLive.length) out.push({ key: 'favlive', title: t('row.favChannels'), items: favLive, variant: 'channel' });
    const recent = app.recentChannels;
    if (recent.length) out.push({ key: 'recent', title: t('row.recentChannels'), items: recent, variant: 'channel' });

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
    <Row
      title={row.title}
      items={row.items}
      variant={row.variant}
      onexplore={row.explore}
      progress={row.progress}
      note={row.note}
      onpick={row.onpick}
      onremove={row.onremove}
    />
  {/each}
</div>

<style>
  .rows {
    position: relative;
    z-index: 2;
    padding-bottom: 60px;
  }
</style>
