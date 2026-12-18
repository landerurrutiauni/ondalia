<!--
  Botón «Filtros» con su panel: género, década, valoración, actor o director
  y orden. Cada elección se aplica al momento; solo aparecen las secciones
  que la lista puede responder.
-->
<script lang="ts">
  import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal';
  import Search from '@lucide/svelte/icons/search';
  import X from '@lucide/svelte/icons/x';
  import { i18n, t } from '../lib/i18n.svelte';
  import { fold } from '../lib/text';
  import { RATING_STEPS, type Facets, type Filters, type Sort } from '../lib/filters';

  /** Películas de Xtream: cuántas faltan por revisar y la descarga en curso. */
  export interface PeopleScan {
    unknown: number;
    running: { done: number; total: number } | null;
    start: () => void;
    stop: () => void;
  }

  // `open` lo guarda la página: al elegir el primer filtro se pasa del cartel
  // a la rejilla y este botón se vuelve a montar, pero el panel sigue abierto.
  let {
    facets,
    filters,
    onchange,
    scan = null,
    open = $bindable(false),
  }: {
    facets: Facets;
    filters: Filters;
    onchange: (f: Filters) => void;
    scan?: PeopleScan | null;
    open?: boolean;
  } = $props();

  let root = $state<HTMLDivElement>();

  const count = $derived(
    (filters.genre !== null ? 1 : 0) +
      (filters.decade !== null ? 1 : 0) +
      (filters.rating !== null ? 1 : 0) +
      (filters.person !== null ? 1 : 0) +
      (filters.sort !== 'list' ? 1 : 0),
  );

  // Actor o director: se escribe y se elige de la lista.
  let query = $state('');
  const showPeople = $derived(facets.people.length > 0 || (scan !== null && (scan.unknown > 0 || !!scan.running)));
  const person = $derived(filters.person === null ? null : facets.people.find((p) => p.key === filters.person));
  const matches = $derived.by(() => {
    const q = fold(query.trim());
    if (!q) return facets.people.slice(0, 10);
    const words = q.split(/\s+/);
    return facets.people.filter((p) => words.every((w) => p.key.includes(w))).slice(0, 10);
  });
  const num = (n: number) => n.toLocaleString(i18n.lang);

  function pickPerson(key: string) {
    query = '';
    set({ person: key });
  }

  const SORT_TEXT = {
    list: 'sort.list',
    added: 'sort.added',
    year: 'sort.year',
    rating: 'sort.rating',
    name: 'sort.name',
  } as const;

  const sorts = $derived(
    (
      [
        ['list', true],
        ['added', facets.hasAdded],
        ['year', facets.hasYear],
        ['rating', facets.hasRating],
        ['name', true],
      ] as [Sort, boolean][]
    )
      .filter(([, ok]) => ok)
      .map(([s]) => s),
  );

  function set(patch: Partial<Filters>) {
    onchange({ ...filters, ...patch });
  }

  function outside(e: MouseEvent) {
    if (open && root && !root.contains(e.target as Node)) open = false;
  }
</script>

<svelte:window onmousedown={outside} onkeydown={(e) => e.key === 'Escape' && (open = false)} />

<div class="filters" bind:this={root}>
  <button class="toggle" class:on={count > 0} onclick={() => (open = !open)} aria-expanded={open} aria-haspopup="dialog">
    <SlidersHorizontal size={17} />
    {t('filters.button')}
    {#if count > 0}<span class="badge">{count}</span>{/if}
  </button>

  {#if open}
    <div class="panel" role="dialog" aria-label={t('filters.button')}>
      {#if facets.genres.length > 0}
        <section>
          <h3>{t('filters.genre')}</h3>
          <div class="chips genres">
            <button class:on={filters.genre === null} aria-pressed={filters.genre === null} onclick={() => set({ genre: null })}>
              {t('filters.anyGenre')}
            </button>
            {#each facets.genres as g (g.key)}
              <button class:on={filters.genre === g.key} aria-pressed={filters.genre === g.key} onclick={() => set({ genre: g.key })}>
                {g.label}
              </button>
            {/each}
          </div>
        </section>
      {/if}

      {#if facets.decades.length > 1}
        <section>
          <h3>{t('filters.year')}</h3>
          <div class="chips">
            <button class:on={filters.decade === null} aria-pressed={filters.decade === null} onclick={() => set({ decade: null })}>
              {t('filters.anyYear')}
            </button>
            {#each facets.decades as d (d)}
              <button class:on={filters.decade === d} aria-pressed={filters.decade === d} onclick={() => set({ decade: d })}>
                {t('filters.decade', { d: String(d) })}
              </button>
            {/each}
          </div>
        </section>
      {/if}

      {#if facets.hasRating}
        <section>
          <h3>{t('filters.rating')}</h3>
          <div class="chips">
            <button class:on={filters.rating === null} aria-pressed={filters.rating === null} onclick={() => set({ rating: null })}>
              {t('filters.anyRating')}
            </button>
            {#each RATING_STEPS as n (n)}
              <button class:on={filters.rating === n} aria-pressed={filters.rating === n} onclick={() => set({ rating: n })}>
                {t('filters.ratingMin', { n: String(n) })}
              </button>
            {/each}
          </div>
        </section>
      {/if}

      {#if showPeople}
        <section>
          <h3>{t('filters.people')}</h3>
          {#if filters.person !== null}
            <div class="chips">
              <button class="on picked" onclick={() => set({ person: null })} aria-label={t('filters.remove', { name: person?.label ?? filters.person })}>
                {person?.label ?? filters.person}
                <X size={15} />
              </button>
            </div>
          {/if}
          <label class="find">
            <Search size={16} />
            <input
              type="search"
              bind:value={query}
              placeholder={t('filters.peopleHint')}
              aria-label={t('filters.peopleHint')}
              onkeydown={(e) => {
                if (e.key === 'Enter' && matches[0]) pickPerson(matches[0].key);
                if (e.key === 'Escape' && query) {
                  e.stopPropagation();
                  query = '';
                }
              }}
            />
          </label>
          {#if matches.length > 0}
            <div class="chips people">
              {#each matches as p (p.key)}
                <button class:on={filters.person === p.key} aria-pressed={filters.person === p.key} onclick={() => pickPerson(p.key)}>
                  {p.label}
                  {#if p.director}<span class="role">{t('filters.directorShort')}</span>{/if}
                  <span class="n">{num(p.count)}</span>
                </button>
              {/each}
            </div>
          {:else if query.trim()}
            <p class="note">{t('filters.peopleNone')}</p>
          {/if}
          {#if scan?.running}
            <div class="scan" role="status">
              <p class="note">{t('filters.scanning', { done: num(scan.running.done), total: num(scan.running.total) })}</p>
              <div class="bar"><span style:width="{(scan.running.done / Math.max(1, scan.running.total)) * 100}%"></span></div>
              <button class="link" onclick={scan.stop}>{t('filters.scanStop')}</button>
            </div>
          {:else if scan && scan.unknown > 0}
            <div class="scan">
              <p class="note">{t('filters.scanNeeded', { n: num(scan.unknown) })}</p>
              <button class="btn secondary small" onclick={scan.start}>{t('filters.scanStart')}</button>
            </div>
          {/if}
        </section>
      {/if}

      <section>
        <h3>{t('filters.sort')}</h3>
        <div class="chips">
          {#each sorts as s (s)}
            <button class:on={filters.sort === s} aria-pressed={filters.sort === s} onclick={() => set({ sort: s })}>
              {t(SORT_TEXT[s])}
            </button>
          {/each}
        </div>
      </section>
    </div>
  {/if}
</div>

<style>
  .filters {
    position: relative;
  }
  .toggle {
    display: inline-flex;
    align-items: center;
    gap: 9px;
    height: 34px;
    padding: 0 12px;
    background: #000;
    border: 1px solid rgba(255, 255, 255, 0.9);
    font-size: 0.95rem;
    font-weight: 600;
  }
  .toggle:hover {
    background: rgba(255, 255, 255, 0.1);
  }
  .badge {
    display: grid;
    place-items: center;
    min-width: 20px;
    height: 20px;
    padding: 0 5px;
    border-radius: 10px;
    background: #fff;
    color: #000;
    font-size: 0.75rem;
    font-weight: 800;
  }

  .panel {
    position: absolute;
    top: calc(100% + 4px);
    left: 0;
    z-index: 10;
    width: min(620px, 86vw);
    max-height: 68vh;
    overflow-y: auto;
    display: grid;
    gap: 20px;
    padding: 20px 22px 22px;
    background: rgba(0, 0, 0, 0.94);
    border: 1px solid rgba(255, 255, 255, 0.15);
    box-shadow: 0 18px 40px rgba(0, 0, 0, 0.6);
  }
  h3 {
    margin-bottom: 10px;
    font-size: 0.85rem;
    font-weight: 600;
    color: var(--text-2);
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .chips.genres {
    max-height: 190px;
    overflow-y: auto;
  }
  .chips button {
    height: 30px;
    padding: 0 13px;
    border-radius: 15px;
    border: 1px solid var(--line-strong);
    font-size: 0.87rem;
    font-weight: 500;
    color: #e5e5e5;
    white-space: nowrap;
    transition:
      border-color 0.15s,
      background 0.15s;
  }
  .chips button:hover {
    border-color: #fff;
    color: #fff;
  }
  .chips button.on {
    background: #fff;
    border-color: #fff;
    color: #000;
    font-weight: 650;
  }
  .chips.people button {
    display: inline-flex;
    align-items: center;
    gap: 7px;
  }
  .chips .n {
    font-size: 0.78rem;
    color: var(--text-3);
    font-variant-numeric: tabular-nums;
  }
  .chips .role {
    font-size: 0.72rem;
    padding: 1px 6px;
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.12);
    color: var(--text-2);
  }
  .chips button.on .n,
  .chips button.on .role {
    color: #444;
  }
  .chips button.picked {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    margin-bottom: 10px;
  }

  .find {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 36px;
    padding: 0 12px;
    margin-bottom: 10px;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
    background: rgba(255, 255, 255, 0.06);
    color: var(--text-2);
  }
  .find:focus-within {
    border-color: #fff;
  }
  .find input {
    flex: 1;
    min-width: 0;
    height: 100%;
    border: 0;
    outline: none;
    background: transparent;
    color: #fff;
    font: inherit;
    font-size: 0.9rem;
  }

  .note {
    margin: 0;
    font-size: 0.85rem;
    color: var(--text-2);
  }
  .scan {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 14px;
    margin-top: 12px;
  }
  .scan .note {
    flex: 1 1 260px;
  }
  .bar {
    flex: 1 1 100%;
    order: 3;
    height: 3px;
    background: rgba(255, 255, 255, 0.15);
  }
  .bar span {
    display: block;
    height: 100%;
    background: var(--accent);
    transition: width 0.3s var(--ease);
  }
  .link {
    font-size: 0.85rem;
    font-weight: 600;
    color: var(--text-2);
  }
  .link:hover {
    color: #fff;
    text-decoration: underline;
  }
</style>
