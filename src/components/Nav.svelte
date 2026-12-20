<!-- Barra de arriba: marca, secciones, búsqueda y menú de listas. -->
<script lang="ts">
  import Search from '@lucide/svelte/icons/search';
  import X from '@lucide/svelte/icons/x';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import Check from '@lucide/svelte/icons/check';
  import Plus from '@lucide/svelte/icons/plus';
  import Pencil from '@lucide/svelte/icons/pencil';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import Settings from '@lucide/svelte/icons/settings';
  import Download from '@lucide/svelte/icons/download';
  import { app, type View } from '../lib/store.svelte';
  import { i18n, t, type TextKey } from '../lib/i18n.svelte';
  import Logo from './Logo.svelte';
  import Avatar from './Avatar.svelte';

  const links: [View, TextKey][] = [
    ['home', 'nav.home'],
    ['live', 'nav.live'],
    ['movies', 'nav.movies'],
    ['series', 'nav.series'],
    ['mylist', 'nav.mylist'],
  ];

  let searchOpen = $state(false);
  let input = $state<HTMLInputElement>();
  let menuOpen = $state(false);
  let menuEl = $state<HTMLDivElement>();

  const searching = $derived(app.search.trim().length > 0);

  function openSearch() {
    searchOpen = true;
    queueMicrotask(() => input?.focus());
  }

  function searchKey(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      app.search = '';
      searchOpen = false;
      input?.blur();
    }
  }

  // «/» abre la búsqueda desde cualquier sitio.
  function globalKey(e: KeyboardEvent) {
    const target = e.target as HTMLElement;
    if (e.key === '/' && !target.closest('input, textarea') && !app.playing?.item && !document.querySelector('[role=dialog]')) {
      e.preventDefault();
      openSearch();
    }
    if (e.key === 'Escape' && menuOpen) menuOpen = false;
  }

  function outside(e: MouseEvent) {
    if (menuOpen && menuEl && !menuEl.contains(e.target as Node)) menuOpen = false;
  }

  function expires(date: string | null): string {
    if (!date) return t('account.never');
    const d = new Date(`${date}T00:00:00`);
    const text = isNaN(d.getTime())
      ? date
      : d.toLocaleDateString(i18n.lang, { day: 'numeric', month: 'long', year: 'numeric' });
    return t('account.expires', { date: text });
  }

  function status(s: string): string {
    return s.toLowerCase() === 'active' ? t('account.active') : s;
  }

  function pick(id: string) {
    menuOpen = false;
    app.selectSource(id);
  }
</script>

<svelte:window onkeydown={globalKey} onmousedown={outside} />

<header class="nav" class:solid={app.scrolled || app.view === 'live' || searching}>
  <button class="brand" onclick={() => app.go('home')} aria-label="Ondalia">
    <Logo size={30} />
  </button>

  <nav aria-label={t('nav.main')}>
    {#each links as [view, key]}
      <button
        class:active={app.view === view && !searching}
        aria-current={app.view === view && !searching ? 'page' : undefined}
        onclick={() => app.go(view)}>{t(key)}</button
      >
    {/each}
  </nav>

  <div class="right">
    <div class="search" class:open={searchOpen || searching}>
      <button class="icon" onclick={openSearch} aria-label={t('search.open')}>
        <Search size={22} />
      </button>
      <input
        bind:this={input}
        bind:value={app.search}
        placeholder={t('search.placeholder')}
        aria-label={t('search.open')}
        onkeydown={searchKey}
        onblur={() => !searching && (searchOpen = false)}
        spellcheck="false"
      />
      {#if searching}
        <button
          class="icon clear"
          onclick={() => {
            app.search = '';
            input?.focus();
          }}
          aria-label={t('search.clear')}><X size={18} /></button
        >
      {/if}
    </div>

    {#if app.activeSource}
      {@const src = app.activeSource}
      <div class="menu" bind:this={menuEl}>
        <button
          class="profile"
          onclick={() => (menuOpen = !menuOpen)}
          aria-haspopup="menu"
          aria-expanded={menuOpen}
          aria-label={t('menu.open')}
        >
          <Avatar id={src.id} name={src.name} />
          {#if app.update}<span class="dot" title={t('update.menu', { v: app.update.version })}></span>{/if}
          <span class="caret" class:up={menuOpen}><ChevronDown size={16} /></span>
        </button>

        {#if menuOpen}
          <div class="dropdown" role="menu">
            <p class="label">{t('menu.lists')}</p>
            {#each app.sources as s (s.id)}
              <button class="item" role="menuitem" onclick={() => pick(s.id)}>
                <Avatar id={s.id} name={s.name} size={28} />
                <span class="grow">{s.name}</span>
                {#if s.id === app.activeId}<Check size={16} />{/if}
              </button>
            {/each}
            {#if app.lib?.account}
              {@const a = app.lib.account}
              <div class="account">
                <span>{t('account.status', { s: status(a.status) })}</span>
                <span>{expires(a.expires)}</span>
                <span>{t('account.connections', { a: a.activeCons, m: a.maxConnections })}</span>
              </div>
            {/if}
            <hr />
            <button
              class="item"
              role="menuitem"
              onclick={() => {
                menuOpen = false;
                app.form = { editing: src };
              }}><Pencil size={18} /><span class="grow">{t('menu.edit')}</span></button
            >
            <button
              class="item"
              role="menuitem"
              onclick={() => {
                menuOpen = false;
                app.reload();
              }}><RefreshCw size={18} /><span class="grow">{t('menu.reload')}</span></button
            >
            <button
              class="item"
              role="menuitem"
              onclick={() => {
                menuOpen = false;
                app.form = { editing: null };
              }}><Plus size={18} /><span class="grow">{t('menu.add')}</span></button
            >
            <hr />
            {#if app.update}
              <button
                class="item update"
                role="menuitem"
                onclick={() => {
                  menuOpen = false;
                  app.openUpdate();
                }}><Download size={18} /><span class="grow">{t('update.menu', { v: app.update.version })}</span></button
              >
            {/if}
            <button
              class="item"
              role="menuitem"
              onclick={() => {
                menuOpen = false;
                app.settingsOpen = true;
              }}><Settings size={18} /><span class="grow">{t('menu.settings')}</span></button
            >
          </div>
        {/if}
      </div>
    {/if}
  </div>
</header>

<style>
  .nav {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    z-index: 20;
    height: var(--nav-h);
    display: flex;
    align-items: center;
    gap: 36px;
    padding: 0 var(--pad-x);
    background: linear-gradient(to bottom, rgba(0, 0, 0, 0.72) 10%, rgba(0, 0, 0, 0));
    transition: background-color 0.35s ease;
  }
  .nav.solid {
    background-color: var(--bg);
  }
  .brand {
    display: flex;
    align-items: center;
    padding: 4px 2px;
  }

  nav {
    display: flex;
    gap: 22px;
  }
  nav button {
    font-size: 0.95rem;
    color: #e5e5e5;
    transition: color 0.2s;
    white-space: nowrap;
  }
  nav button:hover {
    color: var(--text-2);
  }
  nav button.active {
    color: #fff;
    font-weight: 700;
  }

  .right {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 18px;
  }

  .search {
    display: flex;
    align-items: center;
    height: 38px;
    border: 1px solid transparent;
    transition:
      background-color 0.25s,
      border-color 0.25s;
  }
  .search.open {
    background: rgba(0, 0, 0, 0.8);
    border-color: rgba(255, 255, 255, 0.85);
  }
  .icon {
    display: grid;
    place-items: center;
    width: 38px;
    height: 36px;
    color: #fff;
  }
  .search input {
    width: 0;
    padding: 0;
    border: 0;
    background: none;
    color: #fff;
    font-size: 0.95rem;
    transition: width 0.3s var(--ease);
    user-select: text;
  }
  .search.open input {
    width: 250px;
    padding-right: 6px;
  }
  .search input::placeholder {
    color: #8c8c8c;
  }
  .clear {
    width: 32px;
    color: var(--text-2);
  }

  .menu {
    position: relative;
  }
  .profile {
    position: relative;
    display: flex;
    align-items: center;
    gap: 6px;
  }
  /* Aviso de versión nueva sobre el avatar. */
  .dot {
    position: absolute;
    top: -3px;
    left: 24px;
    width: 11px;
    height: 11px;
    border-radius: 50%;
    background: var(--accent-hi);
    box-shadow: 0 0 0 2px #141414;
  }
  .item.update {
    color: var(--accent-hi);
    font-weight: 650;
  }
  .caret {
    display: grid;
    transition: transform 0.2s;
  }
  .caret.up {
    transform: rotate(180deg);
  }
  .dropdown {
    position: absolute;
    right: 0;
    top: calc(100% + 14px);
    width: 270px;
    background: rgba(12, 12, 12, 0.96);
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: var(--radius);
    padding: 10px 0;
    box-shadow: 0 18px 40px rgba(0, 0, 0, 0.6);
    animation: drop 0.16s var(--ease);
  }
  .label {
    padding: 4px 16px 8px;
    font-size: 0.8rem;
    color: var(--text-3);
  }
  .item {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    padding: 8px 16px;
    font-size: 0.92rem;
    text-align: left;
    color: #e5e5e5;
  }
  .item:hover,
  .item:focus-visible {
    background: rgba(255, 255, 255, 0.08);
    color: #fff;
    outline: none;
  }
  .grow {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .account {
    display: grid;
    gap: 2px;
    margin: 8px 16px 0;
    padding: 10px 12px;
    border-radius: var(--radius);
    background: rgba(255, 255, 255, 0.05);
    font-size: 0.8rem;
    color: var(--text-2);
  }
  hr {
    border: 0;
    border-top: 1px solid rgba(255, 255, 255, 0.12);
    margin: 8px 0;
  }
  @keyframes drop {
    from {
      opacity: 0;
      transform: translateY(-6px);
    }
  }

  @media (max-width: 1050px) {
    .nav {
      gap: 22px;
    }
    nav {
      gap: 16px;
    }
    .search.open input {
      width: 170px;
    }
  }
</style>
