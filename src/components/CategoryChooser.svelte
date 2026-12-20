<!--
  Elegir qué categorías se ven. Marcada = se ve. Lo que se oculta no sale
  en Inicio, en las búsquedas ni en las listas. Si hay PIN, ya se pidió
  antes de abrir esta ventana.
-->
<script lang="ts">
  import Search from '@lucide/svelte/icons/search';
  import { errorText, type Kind } from '../lib/api';
  import { app, fold, groupName, hiddenKey } from '../lib/store.svelte';
  import { t } from '../lib/i18n.svelte';
  import Modal from './Modal.svelte';

  const KINDS: Kind[] = ['live', 'movie', 'series'];
  const KIND_TEXT = { live: 'nav.live', movie: 'nav.movies', series: 'nav.series' } as const;
  /** Nombres de categoría que suelen ser de adultos. */
  const ADULT = /adult|xxx|\+\s?18|18\s?\+|porn|er[oó]tic/i;

  let kind = $state<Kind>(KINDS.find((k) => app.allGroups(k).length) ?? 'live');
  let filter = $state('');
  let hidden = $state.raw(new Set(app.hidden));
  let saving = $state(false);
  let error = $state('');

  const all = $derived(app.allGroups(kind));
  const groups = $derived.by(() => {
    const words = fold(filter).split(/\s+/).filter(Boolean);
    if (!words.length) return all;
    return all.filter(([name]) => {
      const k = fold(groupName(name));
      return words.every((w) => k.includes(w));
    });
  });
  const shown = $derived(all.filter(([name]) => !hidden.has(hiddenKey(kind, name))).length);
  const changed = $derived(hidden.size !== app.hidden.size || [...hidden].some((k) => !app.hidden.has(k)));

  function hiddenIn(k: Kind): number {
    return app.allGroups(k).filter(([name]) => hidden.has(hiddenKey(k, name))).length;
  }

  function toggle(name: string, visible: boolean) {
    const next = new Set(hidden);
    if (visible) next.delete(hiddenKey(kind, name));
    else next.add(hiddenKey(kind, name));
    hidden = next;
  }

  /** Mostrar u ocultar todas las que se ven en la lista (con el filtro puesto, solo esas). */
  function setAll(visible: boolean) {
    const next = new Set(hidden);
    for (const [name] of groups) {
      if (visible) next.delete(hiddenKey(kind, name));
      else next.add(hiddenKey(kind, name));
    }
    hidden = next;
  }

  function hideAdult() {
    const next = new Set(hidden);
    for (const k of KINDS) {
      for (const [name] of app.allGroups(k)) if (ADULT.test(name)) next.add(hiddenKey(k, name));
    }
    hidden = next;
  }
  const adultCount = $derived(KINDS.reduce((n, k) => n + app.allGroups(k).filter(([name]) => ADULT.test(name)).length, 0));

  async function save() {
    saving = true;
    error = '';
    try {
      await app.saveHidden([...hidden]);
      app.chooserOpen = false;
      app.toast(t('chooser.saved'));
    } catch (e) {
      error = errorText(e);
    } finally {
      saving = false;
    }
  }
</script>

<Modal onclose={() => (app.chooserOpen = false)} label={t('chooser.title')} width={620}>
  <h2>{t('chooser.title')}</h2>
  <p class="hint">{t('parental.hint')}</p>

  <div class="tabs" role="tablist">
    {#each KINDS as k}
      <button role="tab" aria-selected={kind === k} class:on={kind === k} onclick={() => ((kind = k), (filter = ''))}>
        {t(KIND_TEXT[k])}
        {#if hiddenIn(k)}<span class="off">−{hiddenIn(k)}</span>{/if}
      </button>
    {/each}
  </div>

  <div class="bar">
    <label class="filter">
      <Search size={17} />
      <input bind:value={filter} placeholder={t('chooser.filter')} spellcheck="false" />
    </label>
    <button class="btn ghost small" onclick={() => setAll(true)}>{t('chooser.showAll')}</button>
    <button class="btn ghost small" onclick={() => setAll(false)}>{t('chooser.hideAll')}</button>
  </div>

  <p class="count">{t('chooser.count', { shown, total: all.length })}</p>
  <ul class="list">
    {#each groups as [name, n] (name)}
      {@const visible = !hidden.has(hiddenKey(kind, name))}
      <li>
        <label class:off={!visible}>
          <input type="checkbox" checked={visible} onchange={(e) => toggle(name, e.currentTarget.checked)} />
          <span class="name">{groupName(name)}</span>
          <span class="n">{n}</span>
        </label>
      </li>
    {:else}
      <li class="none">{t('chooser.noMatch')}</li>
    {/each}
  </ul>

  {#if error}<p class="error" role="alert">{error}</p>{/if}
  <div class="foot">
    {#if adultCount}
      <button class="btn ghost small" onclick={hideAdult}>{t('chooser.hideAdult')}</button>
    {/if}
    <span class="grow"></span>
    <button class="btn ghost small" onclick={() => (app.chooserOpen = false)}>{t('form.cancel')}</button>
    <button class="btn primary small" onclick={save} disabled={saving || !changed}>{t('chooser.save')}</button>
  </div>
</Modal>

<style>
  h2 {
    font-size: 1.35rem;
    font-weight: 750;
    padding-right: 30px;
  }
  .hint {
    margin-top: 6px;
    color: var(--text-2);
    font-size: 0.9rem;
  }
  .tabs {
    display: flex;
    gap: 4px;
    margin-top: 18px;
    border-bottom: 1px solid var(--line);
  }
  .tabs button {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 9px 14px;
    font-weight: 600;
    color: var(--text-2);
    border-bottom: 2px solid transparent;
    margin-bottom: -1px;
  }
  .tabs button:hover {
    color: #fff;
  }
  .tabs button.on {
    color: #fff;
    border-bottom-color: var(--accent);
  }
  .tabs .off {
    font-size: 0.78rem;
    font-weight: 700;
    color: var(--accent-hi);
  }
  .bar {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 14px;
  }
  .filter {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 12px;
    height: 38px;
    border-radius: var(--radius);
    background: #2a2a2a;
    color: var(--text-2);
  }
  .filter input {
    flex: 1;
    min-width: 0;
    background: none;
    border: 0;
    outline: none;
    color: #fff;
    font: inherit;
  }
  .filter:focus-within {
    outline: 2px solid var(--accent);
  }
  .count {
    margin: 12px 0 6px;
    font-size: 0.85rem;
    color: var(--text-3);
  }
  .list {
    list-style: none;
    margin: 0;
    padding: 0;
    max-height: min(46vh, 420px);
    overflow-y: auto;
    border-radius: var(--radius);
    background: #1f1f1f;
  }
  .list label {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 9px 14px;
    cursor: pointer;
  }
  .list label:hover {
    background: rgba(255, 255, 255, 0.05);
  }
  .list input {
    width: 17px;
    height: 17px;
    accent-color: var(--accent);
    flex: none;
  }
  .list .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .list .off .name {
    color: var(--text-3);
    text-decoration: line-through;
  }
  .list .n {
    color: var(--text-3);
    font-size: 0.85rem;
    font-variant-numeric: tabular-nums;
  }
  .none {
    padding: 18px 14px;
    color: var(--text-3);
  }
  .error {
    margin-top: 12px;
    color: #ffb4b6;
  }
  .foot {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 20px;
  }
  .grow {
    flex: 1;
  }
</style>
