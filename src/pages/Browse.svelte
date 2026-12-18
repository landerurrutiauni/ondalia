<!-- Películas o Series: cartel, selector de categoría y filas o rejilla. -->
<script lang="ts">
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import ArrowLeft from '@lucide/svelte/icons/arrow-left';
  import { app, groupName } from '../lib/store.svelte';
  import { t, tn } from '../lib/i18n.svelte';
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

  let open = $state(false);
  let picker = $state<HTMLDivElement>();

  function choose(name: string | null) {
    open = false;
    app.category = { ...app.category, [kind]: name };
    document.querySelector('main')?.scrollTo({ top: 0 });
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
{:else if current}
  <div class="grid-page">
    <div class="head">
      <button class="back" onclick={() => choose(null)} aria-label={t('browse.back', { page: pageTitle })}>
        <ArrowLeft size={22} />
      </button>
      <span class="crumb">{pageTitle}</span>
      {@render categoryPicker()}
      <span class="count">{tn(kind === 'movie' ? 'count.movie' : 'count.series', current.items.length)}</span>
    </div>
    <Grid items={current.items} variant="poster" />
  </div>
{:else}
  <div class="hero">
    <Billboard kinds={[kind]} />
    <div class="head floating">
      <h1>{pageTitle}</h1>
      {@render categoryPicker()}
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
