<!--
  Ondalia. La página es transparente: la ventana pinta el fondo y el vídeo
  (una ventana nativa de VLC) se ve por los huecos que deja el reproductor.
  Mientras el reproductor ocupa la ventana, el resto se oculta.
-->
<script lang="ts">
  import { onMount } from 'svelte';
  import X from '@lucide/svelte/icons/x';
  import { errorText } from './lib/api';
  import { app } from './lib/store.svelte';
  import { hole } from './lib/hole.svelte';
  import { t } from './lib/i18n.svelte';
  import Nav from './components/Nav.svelte';
  import Welcome from './components/Welcome.svelte';
  import LoadState from './components/LoadState.svelte';
  import DetailModal from './components/DetailModal.svelte';
  import SourceForm from './components/SourceForm.svelte';
  import Settings from './components/Settings.svelte';
  import ConfirmDialog from './components/ConfirmDialog.svelte';
  import CategoryChooser from './components/CategoryChooser.svelte';
  import PinDialog from './components/PinDialog.svelte';
  import UpdateDialog from './components/UpdateDialog.svelte';
  import Toasts from './components/Toasts.svelte';
  import Intro from './components/Intro.svelte';
  import Home from './pages/Home.svelte';
  import Browse from './pages/Browse.svelte';
  import LivePage from './pages/LivePage.svelte';
  import MyList from './pages/MyList.svelte';
  import SearchPage from './pages/SearchPage.svelte';
  import Player from './player/Player.svelte';

  let fatal = $state<string | null>(null);
  let intro = $state(false);
  let main = $state<HTMLElement>();
  let warningsSeen = $state<string | null>(null);

  onMount(() => {
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    intro = !reduced;
    app
      .start()
      .then(() => {
        const dev = app.init?.dev;
        if (dev && (dev.view || dev.play || dev.demo || dev.lang)) intro = false;
      })
      .catch((e) => (fatal = errorText(e)));
  });

  const searching = $derived(app.search.trim().length > 0);
  const large = $derived(!!app.playing && app.layout === 'large');

  // Todo el fondo menos el rectángulo del vídeo (regla par-impar: el segundo
  // contorno, dentro del primero, queda como agujero).
  const backdropClip = $derived.by(() => {
    const r = hole.rect;
    if (!r) return 'none';
    const [x1, y1, x2, y2] = [r.x, r.y, r.x + r.w, r.y + r.h].map((v) => `${v}px`);
    return `polygon(evenodd, 0 0, 100% 0, 100% 100%, 0 100%, 0 0, ${x1} ${y1}, ${x1} ${y2}, ${x2} ${y2}, ${x2} ${y1}, ${x1} ${y1})`;
  });
  const fixedPage = $derived(app.view === 'live' && !searching && !!app.lib);

  // Al cambiar de sección, arriba del todo.
  $effect(() => {
    void app.view;
    void app.category;
    void searching;
    if (main) main.scrollTop = 0;
    app.scrolled = false;
  });
</script>

<!--
  El fondo lo pinta la página, con un agujero justo donde está el vídeo. Si lo
  dejara a la ventana, al encoger el vídeo (de grande a pequeño) Windows no
  repinta la zona que deja libre y quedan recuadros negros y grises.
-->
<div class="backdrop" style:clip-path={backdropClip} aria-hidden="true"></div>

{#if fatal}
  <div class="fatal" role="alert">
    <p>{fatal}</p>
  </div>
{:else if app.init}
  {#if app.welcome}
    <Welcome />
  {:else}
    <div class="shell" class:hidden={large}>
      <Nav />
      <main
        bind:this={main}
        class:fixed={fixedPage}
        onscroll={() => (app.scrolled = (main?.scrollTop ?? 0) > 8)}
      >
        {#if app.loading || app.loadError}
          <LoadState />
        {:else if app.lib}
          {#if app.lib.warnings.length && warningsSeen !== app.lib.sourceId}
            <div class="warnings" role="status">
              <div>
                <strong>{t('warnings.title')}</strong>
                {#each app.lib.warnings as w}<p>{w}</p>{/each}
              </div>
              <button class="round small" onclick={() => (warningsSeen = app.lib!.sourceId)} aria-label={t('detail.close')}><X size={16} /></button>
            </div>
          {/if}
          {#key app.lib.sourceId}
            {#if searching}
              <SearchPage />
            {:else if app.view === 'home'}
              <Home />
            {:else if app.view === 'live'}
              <LivePage />
            {:else if app.view === 'movies'}
              <Browse kind="movie" />
            {:else if app.view === 'series'}
              <Browse kind="series" />
            {:else if app.view === 'mylist'}
              <MyList />
            {/if}
          {/key}
        {/if}
      </main>
    </div>
  {/if}

  {#if large}
    <Player />
  {/if}
  {#if app.detail}
    <DetailModal item={app.detail} />
  {/if}
  {#if app.settingsOpen}
    <Settings />
  {/if}
  {#if app.form}
    <SourceForm editing={app.form.editing} />
  {/if}
  {#if app.confirmDelete}
    <ConfirmDialog source={app.confirmDelete} />
  {/if}
  {#if app.chooserOpen}
    <CategoryChooser />
  {/if}
  {#if app.pinDialog}
    <PinDialog mode={app.pinDialog} />
  {/if}
  {#if app.updateOpen && app.update}
    <UpdateDialog update={app.update} />
  {/if}
  <Toasts />
{/if}

{#if intro}
  <Intro ondone={() => (intro = false)} />
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: -1;
    background: var(--bg);
    pointer-events: none;
  }
  .shell {
    height: 100%;
  }
  .shell.hidden {
    visibility: hidden;
  }
  main {
    height: 100%;
    overflow-y: auto;
    overflow-x: hidden;
  }
  main.fixed {
    overflow: hidden;
  }
  .warnings {
    position: fixed;
    top: calc(var(--nav-h) + 8px);
    left: 50%;
    transform: translateX(-50%);
    z-index: 15;
    display: flex;
    gap: 16px;
    align-items: flex-start;
    width: min(680px, 90vw);
    padding: 14px 14px 14px 18px;
    border-radius: var(--radius);
    background: rgba(30, 30, 30, 0.97);
    border-left: 3px solid #f5b544;
    box-shadow: 0 12px 30px rgba(0, 0, 0, 0.5);
    font-size: 0.9rem;
  }
  .warnings div {
    flex: 1;
  }
  .warnings p {
    color: var(--text-2);
    margin-top: 4px;
  }
  .fatal {
    height: 100%;
    display: grid;
    place-items: center;
    padding: 40px;
    color: #ffb4b6;
    text-align: center;
  }
</style>
