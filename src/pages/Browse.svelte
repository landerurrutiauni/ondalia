<!-- Películas o Series: cartel, selector de categoría y filas o rejilla. -->
<script lang="ts">
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import ArrowLeft from '@lucide/svelte/icons/arrow-left';
  import X from '@lucide/svelte/icons/x';
  import { app, groupName } from '../lib/store.svelte';
  import { i18n, t, tn } from '../lib/i18n.svelte';
  import { NO_FILTERS, applyFilters, facets, isActive, type Filters } from '../lib/filters';
  import FilterPanel, { type PeopleScan } from '../components/FilterPanel.svelte';
  import Billboard from '../components/Billboard.svelte';
  import Row from '../components/Row.svelte';
  import Grid from '../components/Grid.svelte';
  import Empty from '../components/Empty.svelte';

  let { kind }: { kind: 'movie' | 'series' } = $props();

  const lib = $derived(app.lib!);
  const groups = $derived(lib.groups[kind]);
  const pageTitle = $derived(kind === 'movie' ? t('nav.movies') : t('nav.series'));
  const selected = $derived(app.category[kind]);
  const current = $derived(selected === null ? null : groups.find((g) => g.name === selected) ?? null);

  // Filtros: se aplican sobre la categoría elegida (o sobre todo).
  const filters = $derived(app.filters[kind]);
  const filtering = $derived(isActive(filters));
  const base = $derived(current ? current.items : lib.byKind[kind]);
  const available = $derived(facets(base, app.people));
  const collator = $derived(new Intl.Collator(i18n.lang, { numeric: true, sensitivity: 'base' }));
  const results = $derived(filtering ? applyFilters(base, filters, collator, app.people) : base);

  // Reparto de las películas de Xtream: cuántas faltan por revisar.
  const unknown = $derived(kind === 'movie' ? app.peopleUnknown().length : 0);
  const scan = $derived<PeopleScan | null>(
    kind === 'movie' && (unknown > 0 || app.peopleScan)
      ? {
          unknown,
          running: app.peopleScan,
          start: () => app.scanPeople(),
          stop: () => app.stopPeopleScan(),
        }
      : null,
  );

  const SORT_TEXT = {
    list: 'sort.list',
    added: 'sort.added',
    year: 'sort.year',
    rating: 'sort.rating',
    name: 'sort.name',
  } as const;

  // Lo que está filtrado, para mostrarlo como etiquetas que se pueden quitar.
  const chips = $derived.by(() => {
    const out: { label: string; clear: Partial<Filters> }[] = [];
    if (filters.genre !== null) {
      const g = available.genres.find((x) => x.key === filters.genre);
      out.push({ label: g?.label ?? filters.genre, clear: { genre: null } });
    }
    if (filters.decade !== null) out.push({ label: t('filters.decade', { d: String(filters.decade) }), clear: { decade: null } });
    if (filters.rating !== null) out.push({ label: t('filters.ratingMin', { n: String(filters.rating) }), clear: { rating: null } });
    if (filters.person !== null) {
      const p = available.people.find((x) => x.key === filters.person);
      out.push({ label: p?.label ?? filters.person, clear: { person: null } });
    }
    if (filters.sort !== 'list') out.push({ label: t(SORT_TEXT[filters.sort]), clear: { sort: 'list' } });
    return out;
  });

  let open = $state(false);
  let filtersOpen = $state(false);
  let picker = $state<HTMLDivElement>();

  function top() {
    document.querySelector('main')?.scrollTo({ top: 0 });
  }

  function choose(name: string | null) {
    open = false;
    app.category = { ...app.category, [kind]: name };
    top();
  }

  function setFilters(f: Filters) {
    app.filters = { ...app.filters, [kind]: f };
    top();
  }

  function backToRows() {
    app.filters = { ...app.filters, [kind]: { ...NO_FILTERS } };
    choose(null);
  }

  function outside(e: MouseEvent) {
    if (open && picker && !picker.contains(e.target as Node)) open = false;
  }
</script>

<svelte:window onmousedown={outside} onkeydown={(e) => e.key === 'Escape' && (open = false)} />

{#snippet categoryPicker()}
  <div class="picker" bind:this={picker}>
    <button class="picker-btn" onclick={() => (open = !open)} aria-expanded={open} aria-haspopup="listbox">
      {current ? groupName(current.name) : t('browse.categories')}
      <ChevronDown size={18} />
    </button>
    {#if open}
      <div class="picker-list" role="listbox" aria-label={t('browse.categories')}>
        <button role="option" aria-selected={!current} class:on={!current} onclick={() => choose(null)}>{t('browse.all')}</button>
        {#each groups as g (g.name)}
          <button role="option" aria-selected={current?.name === g.name} class:on={current?.name === g.name} onclick={() => choose(g.name)}>
            {groupName(g.name)}
          </button>
        {/each}
      </div>
    {/if}
  </div>
{/snippet}

{#if lib.byKind[kind].length === 0}
  <Empty title={t('browse.empty', { what: t(kind === 'movie' ? 'what.movie' : 'what.series') })} body={t('browse.emptyHint')} />
{:else if current || filtering}
  <div class="grid-page">
    <div class="head">
      <button class="back" onclick={backToRows} aria-label={t('browse.back', { page: pageTitle })}>
        <ArrowLeft size={22} />
      </button>
      <span class="crumb">{pageTitle}</span>
      {@render categoryPicker()}
      <FilterPanel facets={available} {filters} onchange={setFilters} {scan} bind:open={filtersOpen} />
      <span class="count">{tn(kind === 'movie' ? 'count.movie' : 'count.series', results.length)}</span>
    </div>
    {#if chips.length > 0}
      <div class="active">
        {#each chips as c (c.label)}
          <button class="chip" onclick={() => setFilters({ ...filters, ...c.clear })} aria-label={t('filters.remove', { name: c.label })}>
            {c.label}
            <X size={15} />
          </button>
        {/each}
        <button class="clear" onclick={() => setFilters({ ...NO_FILTERS })}>{t('filters.clear')}</button>
      </div>
    {/if}
    {#if filters.person !== null && scan}
      <div class="more" role="status">
        {#if scan.running}
          <span>{t('filters.scanning', { done: scan.running.done.toLocaleString(i18n.lang), total: scan.running.total.toLocaleString(i18n.lang) })}</span>
        {:else}
          <span>{t('filters.scanMore', { n: scan.unknown.toLocaleString(i18n.lang) })}</span>
          <button class="btn secondary small" onclick={scan.start}>{t('filters.scanStart')}</button>
        {/if}
      </div>
    {/if}
    {#if results.length > 0}
      <Grid items={results} variant="poster" />
    {:else}
      <Empty title={t('filters.none')} body={t('filters.noneHint')}>
        <button class="btn secondary" onclick={() => setFilters({ ...NO_FILTERS })}>{t('filters.clear')}</button>
      </Empty>
    {/if}
  </div>
{:else}
  <div class="hero">
    <Billboard kinds={[kind]} />
    <div class="head floating">
      <h1>{pageTitle}</h1>
      {@render categoryPicker()}
      <FilterPanel facets={available} {filters} onchange={setFilters} {scan} bind:open={filtersOpen} />
    </div>
  </div>
  <div class="rows">
    {#each groups as g (g.name)}
      <Row title={groupName(g.name)} items={g.items} onexplore={() => choose(g.name)} />
    {/each}
  </div>
{/if}

<style>
  .hero {
    position: relative;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 22px;
    padding: calc(var(--nav-h) + 12px) var(--pad-x) 26px;
  }
  .head.floating {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    z-index: 4;
    padding-top: calc(var(--nav-h) + 4px);
  }
  h1 {
    font-size: clamp(1.6rem, 2.4vw, 2.4rem);
    font-weight: 750;
    letter-spacing: -0.02em;
  }
  .crumb {
    font-size: 1.5rem;
    font-weight: 750;
    color: var(--text-2);
  }
  .back {
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    border-radius: 50%;
    color: #fff;
  }
  .back:hover {
    background: rgba(255, 255, 255, 0.1);
  }
  .count {
    color: var(--text-3);
    font-size: 0.95rem;
  }

  .active {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin: -12px var(--pad-x) 24px;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 30px;
    padding: 0 10px 0 13px;
    border-radius: 15px;
    background: rgba(255, 255, 255, 0.12);
    font-size: 0.87rem;
    font-weight: 600;
  }
  .chip:hover {
    background: rgba(255, 255, 255, 0.2);
  }
  .more {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 16px;
    margin: -8px var(--pad-x) 24px;
    font-size: 0.9rem;
    color: var(--text-2);
  }
  .clear {
    margin-left: 6px;
    font-size: 0.87rem;
    font-weight: 600;
    color: var(--text-2);
  }
  .clear:hover {
    color: #fff;
    text-decoration: underline;
  }

  .picker {
    position: relative;
  }
  .picker-btn {
    display: inline-flex;
    align-items: center;
    gap: 18px;
    height: 34px;
    padding: 0 10px 0 12px;
    background: #000;
    border: 1px solid rgba(255, 255, 255, 0.9);
    font-size: 0.95rem;
    font-weight: 600;
    max-width: 380px;
  }
  .picker-btn:hover {
    background: rgba(255, 255, 255, 0.1);
  }
  .picker-list {
    position: absolute;
    top: calc(100% + 4px);
    left: 0;
    z-index: 10;
    width: min(760px, 80vw);
    max-height: 62vh;
    overflow-y: auto;
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    padding: 10px 0;
    background: rgba(0, 0, 0, 0.94);
    border: 1px solid rgba(255, 255, 255, 0.15);
    box-shadow: 0 18px 40px rgba(0, 0, 0, 0.6);
  }
  .picker-list button {
    padding: 5px 18px;
    text-align: left;
    font-size: 0.9rem;
    color: #e5e5e5;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .picker-list button:hover,
  .picker-list button:focus-visible {
    text-decoration: underline;
    color: #fff;
    outline: none;
  }
  .picker-list button.on {
    color: #fff;
    font-weight: 700;
  }

  .rows {
    position: relative;
    z-index: 2;
    padding-bottom: 60px;
  }
  .grid-page {
    padding-bottom: 60px;
  }
</style>
