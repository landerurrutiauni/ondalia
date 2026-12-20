<!--
  Reproductor a toda ventana, con controles al estilo de las plataformas:
  volver arriba a la izquierda, barra de progreso a todo lo ancho y botones
  debajo. Clic en el vídeo pausa; doble clic, pantalla completa.
-->
<script lang="ts">
  import { untrack } from 'svelte';
  import ArrowLeft from '@lucide/svelte/icons/arrow-left';
  import Play from '@lucide/svelte/icons/play';
  import Pause from '@lucide/svelte/icons/pause';
  import Volume2 from '@lucide/svelte/icons/volume-2';
  import Volume1 from '@lucide/svelte/icons/volume-1';
  import VolumeX from '@lucide/svelte/icons/volume-x';
  import Maximize from '@lucide/svelte/icons/maximize';
  import Minimize from '@lucide/svelte/icons/minimize';
  import Minimize2 from '@lucide/svelte/icons/minimize-2';
  import SkipForward from '@lucide/svelte/icons/skip-forward';
  import ChevronUp from '@lucide/svelte/icons/chevron-up';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import Undo2 from '@lucide/svelte/icons/undo-2';
  import { api } from '../lib/api';
  import { app } from '../lib/store.svelte';
  import { t } from '../lib/i18n.svelte';
  import VideoHole from '../components/VideoHole.svelte';
  import StatusLayer from './StatusLayer.svelte';
  import SeekBar from './SeekBar.svelte';
  import SkipIcon from './SkipIcon.svelte';
  import TracksMenu from './TracksMenu.svelte';
  import { trackLabels } from './tracks';

  const p = $derived(app.playing!);
  const s = $derived(app.status);
  const live = $derived(p.item.kind === 'live');
  const playing = $derived(s?.phase === 'playing');
  const canSeek = $derived(!live && playing && !!s?.seekable && (s?.length ?? 0) > 0);

  // Los controles se esconden si no se mueve el ratón.
  let idle = $state(false);
  let idleTimer = 0;
  function wake() {
    idle = false;
    clearTimeout(idleTimer);
    idleTimer = window.setTimeout(() => (idle = true), 3000);
  }
  $effect(() => {
    wake();
    return () => clearTimeout(idleTimer);
  });
  // Al empezar a verse la imagen, los controles se quedan un momento visibles.
  $effect(() => {
    if (playing) untrack(wake);
  });
  // Audio y subtítulos: el menú solo sale si hay algo que elegir.
  let tracksOpen = $state(false);
  const hasTracks = $derived((s?.subtitles.length ?? 0) > 0 || (s?.audioTracks.length ?? 0) > 1);

  // Lo elegido en el vídeo anterior se aplica al siguiente, una vez por vídeo
  // y en cuanto VLC dice qué pistas tiene.
  let applied: object | null = null;
  let lastSub = -1;
  $effect(() => {
    const st = s;
    const cur = p;
    if (!st || !playing || applied === cur) return;
    if (st.subtitles.length === 0 && st.audioTracks.length === 0) return;
    applied = cur;
    const prefs = untrack(() => app.trackPrefs);
    if (prefs.audio) {
      const a = trackLabels(st.audioTracks).find((x) => x.label === prefs.audio);
      if (a && a.id !== st.audioTrack) api.playerAudioTrack(a.id);
    }
    if (prefs.subtitle === null) {
      if (st.subtitle >= 0) api.playerSubtitle(-1);
    } else if (prefs.subtitle) {
      const sub = trackLabels(st.subtitles).find((x) => x.label === prefs.subtitle);
      if (sub && sub.id !== st.subtitle) api.playerSubtitle(sub.id);
    }
  });
  $effect(() => {
    if (s && s.subtitle >= 0) lastSub = s.subtitle;
  });

  /** Tecla C: quita los subtítulos o vuelve a poner los últimos. */
  function toggleSubtitles() {
    if (!s || s.subtitles.length === 0) return;
    const labels = trackLabels(s.subtitles);
    if (s.subtitle >= 0) {
      app.trackPrefs.subtitle = null;
      api.playerSubtitle(-1);
    } else {
      const next = labels.find((x) => x.id === lastSub) ?? labels[0];
      app.trackPrefs.subtitle = next.label;
      api.playerSubtitle(next.id);
    }
  }

  // En las capturas automáticas (modo de desarrollo) no se esconden.
  const hideUi = $derived(idle && playing && !s?.paused && !tracksOpen && !app.init?.dev.play);

  // Icono grande en el centro al pausar o saltar.
  let flash = $state<{ kind: 'play' | 'pause' | 'back' | 'fwd'; n: number } | null>(null);
  let flashTimer = 0;
  function showFlash(kind: 'play' | 'pause' | 'back' | 'fwd') {
    flash = { kind, n: (flash?.n ?? 0) + 1 };
    clearTimeout(flashTimer);
    flashTimer = window.setTimeout(() => (flash = null), 650);
  }

  function togglePause() {
    if (!playing || !s) return;
    const paused = !s.paused;
    app.setPaused(paused);
    showFlash(paused ? 'pause' : 'play');
  }

  function skip(ms: number) {
    if (!canSeek) return;
    api.playerSeek(ms, true);
    showFlash(ms < 0 ? 'back' : 'fwd');
  }

  // Un clic pausa; dos clics seguidos cambian la pantalla completa sin pausar.
  let clickTimer = 0;
  function clickVideo() {
    clearTimeout(clickTimer);
    if (tracksOpen) {
      tracksOpen = false;
      return;
    }
    clickTimer = window.setTimeout(togglePause, 260);
  }
  function dblVideo() {
    clearTimeout(clickTimer);
    app.setFullscreen(!app.fullscreen);
  }

  function keydown(e: KeyboardEvent) {
    if (document.querySelector('[role=dialog]')) return;
    const target = e.target as HTMLElement;
    if (target.closest('input, textarea, select')) return;
    wake();
    switch (e.key) {
      case ' ':
      case 'k':
      case 'K':
        e.preventDefault();
        togglePause();
        break;
      case 'ArrowLeft':
        e.preventDefault();
        skip(-10_000);
        break;
      case 'ArrowRight':
        e.preventDefault();
        skip(10_000);
        break;
      case 'ArrowUp':
        e.preventDefault();
        app.setVolume(app.volume + 5, false);
        break;
      case 'ArrowDown':
        e.preventDefault();
        app.setVolume(app.volume - 5);
        break;
      case 'm':
      case 'M':
        app.setVolume(app.volume, !app.muted);
        break;
      case 'f':
      case 'F':
        app.setFullscreen(!app.fullscreen);
        break;
      case 'c':
      case 'C':
        toggleSubtitles();
        break;
      case 'PageUp':
        e.preventDefault();
        app.zap(-1);
        break;
      case 'PageDown':
        e.preventDefault();
        app.zap(1);
        break;
      case 'Backspace':
        if (!live) break;
        e.preventDefault();
        app.lastChannel();
        break;
      case 'Escape':
        e.preventDefault();
        if (tracksOpen) tracksOpen = false;
        else app.back();
        break;
    }
  }

  const VolIcon = $derived(app.muted || app.volume === 0 ? VolumeX : app.volume < 50 ? Volume1 : Volume2);
</script>

<svelte:window onkeydown={keydown} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="player" class:hide-ui={hideUi} onmousemove={wake} onmousedown={wake}>
  <VideoHole>
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <div class="surface" onclick={clickVideo} ondblclick={dblVideo}></div>
  </VideoHole>

  <StatusLayer />

  {#if flash}
    {#key flash.n}
      <div class="flash" aria-hidden="true">
        {#if flash.kind === 'pause'}<Pause size={46} fill="currentColor" strokeWidth={0} />
        {:else if flash.kind === 'play'}<Play size={46} fill="currentColor" strokeWidth={0} />
        {:else}<SkipIcon forward={flash.kind === 'fwd'} size={50} />{/if}
      </div>
    {/key}
  {/if}

  <div class="top ui">
    <button class="icon-btn" onclick={() => app.back()} aria-label={t('player.back')}>
      <ArrowLeft size={34} />
    </button>
    {#if live}
      <span class="live"><i></i>{t('live')}</span>
    {/if}
  </div>

  <div class="bottom ui">
    {#if canSeek}
      <SeekBar />
    {/if}
    <div class="controls">
      <div class="group">
        <button class="icon-btn" onclick={togglePause} disabled={!playing} aria-label={s?.paused ? t('player.play') : t('player.pause')}>
          {#if s?.paused}<Play size={34} fill="currentColor" strokeWidth={0} />{:else}<Pause size={34} fill="currentColor" strokeWidth={0} />{/if}
        </button>
        {#if live}
          {#if p.zap && p.zap.length > 1}
            <button class="icon-btn" onclick={() => app.zap(-1)} aria-label={t('player.prevChannel')} title={t('player.prevChannel')}>
              <ChevronUp size={32} />
            </button>
            <button class="icon-btn" onclick={() => app.zap(1)} aria-label={t('player.nextChannel')} title={t('player.nextChannel')}>
              <ChevronDown size={32} />
            </button>
          {/if}
          {#if app.hasLastChannel}
            <button class="icon-btn" onclick={() => app.lastChannel()} aria-label={t('player.lastChannel')} title={t('player.lastChannel')}>
              <Undo2 size={28} />
            </button>
          {/if}
        {:else}
          <button class="icon-btn" onclick={() => skip(-10_000)} disabled={!canSeek} aria-label={t('player.back10')}>
            <SkipIcon size={34} />
          </button>
          <button class="icon-btn" onclick={() => skip(10_000)} disabled={!canSeek} aria-label={t('player.fwd10')}>
            <SkipIcon forward size={34} />
          </button>
        {/if}
        <div class="volume">
          <button
            class="icon-btn"
            onclick={() => app.setVolume(app.volume, !app.muted)}
            aria-label={app.muted ? t('player.unmute') : t('player.mute')}
          >
            <VolIcon size={30} />
          </button>
          <input
            type="range"
            min="0"
            max="100"
            step="1"
            value={app.muted ? 0 : app.volume}
            oninput={(e) => app.setVolume(+e.currentTarget.value, false)}
            aria-label={t('player.volume')}
            style="--v:{app.muted ? 0 : app.volume}%"
          />
        </div>
      </div>

      <div class="title">
        <strong>{p.req.title}</strong>
        {#if p.req.subtitle && !live}<span>{p.req.subtitle}</span>{/if}
      </div>

      <div class="group right">
        {#if app.nextEpisode && playing}
          <button class="icon-btn" onclick={() => app.playNextEpisode()} aria-label={t('player.nextEpisode')} title={t('player.nextEpisode')}>
            <SkipForward size={30} fill="currentColor" />
          </button>
        {/if}
        {#if hasTracks}
          <TracksMenu bind:open={tracksOpen} />
        {/if}
        {#if live && app.view === 'live'}
          <button class="icon-btn" onclick={() => (app.fullscreen ? app.setFullscreen(false).then(() => (app.layout = 'mini')) : (app.layout = 'mini'))} aria-label={t('player.small')} title={t('player.small')}>
            <Minimize2 size={28} />
          </button>
        {/if}
        <button
          class="icon-btn"
          onclick={() => app.setFullscreen(!app.fullscreen)}
          aria-label={app.fullscreen ? t('player.exitFullscreen') : t('player.fullscreen')}
          title={app.fullscreen ? t('player.exitFullscreen') : t('player.fullscreen')}
        >
          {#if app.fullscreen}<Minimize size={30} />{:else}<Maximize size={30} />{/if}
        </button>
      </div>
    </div>
  </div>
</div>

<style>
  .player {
    position: fixed;
    inset: 0;
    z-index: 30;
    background: transparent;
  }
  .player.hide-ui {
    cursor: none;
  }
  .surface {
    position: absolute;
    inset: 0;
  }

  .ui {
    position: absolute;
    left: 0;
    right: 0;
    z-index: 4;
    transition: opacity 0.35s ease;
  }
  .hide-ui .ui {
    opacity: 0;
    pointer-events: none;
  }
  .top {
    top: 0;
    display: flex;
    align-items: center;
    gap: 18px;
    padding: 22px 28px 60px;
    background: linear-gradient(to bottom, rgba(0, 0, 0, 0.62), transparent);
  }
  .bottom {
    bottom: 0;
    padding: 80px 30px 22px;
    background: linear-gradient(to top, rgba(0, 0, 0, 0.78) 10%, transparent);
  }

  .icon-btn {
    display: grid;
    place-items: center;
    width: 52px;
    height: 52px;
    color: #fff;
    border-radius: 50%;
    transition:
      transform 0.15s var(--ease),
      opacity 0.15s;
  }
  .icon-btn:hover:not(:disabled) {
    transform: scale(1.18);
  }
  .icon-btn:disabled {
    opacity: 0.35;
  }

  .controls {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    gap: 16px;
    margin-top: 6px;
  }
  .group {
    display: flex;
    align-items: center;
    gap: 14px;
  }
  .group.right {
    justify-content: flex-end;
  }
  .title {
    display: flex;
    align-items: baseline;
    gap: 14px;
    min-width: 0;
    max-width: 46vw;
    font-size: 1.15rem;
    white-space: nowrap;
  }
  .title strong {
    font-weight: 750;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .title span {
    color: #d0d0d0;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .volume {
    display: flex;
    align-items: center;
  }
  .volume input {
    width: 0;
    opacity: 0;
    transition:
      width 0.25s var(--ease),
      opacity 0.2s;
    appearance: none;
    height: 4px;
    border-radius: 4px;
    background: linear-gradient(to right, #fff var(--v), rgba(255, 255, 255, 0.3) var(--v));
    cursor: pointer;
  }
  .volume:hover input,
  .volume input:focus-visible {
    width: 110px;
    opacity: 1;
    margin-left: 4px;
  }
  .volume input::-webkit-slider-thumb {
    appearance: none;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: #fff;
  }

  .live {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    font-weight: 700;
    font-size: 1rem;
  }
  .live i {
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--live);
    box-shadow: 0 0 0 4px rgba(255, 92, 97, 0.25);
  }

  .flash {
    position: absolute;
    top: 50%;
    left: 50%;
    z-index: 5;
    display: grid;
    place-items: center;
    width: 96px;
    height: 96px;
    margin: -48px 0 0 -48px;
    border-radius: 50%;
    background: rgba(0, 0, 0, 0.5);
    color: #fff;
    pointer-events: none;
    animation: flash 0.65s ease forwards;
  }
  @keyframes flash {
    from {
      opacity: 1;
      transform: scale(0.85);
    }
    to {
      opacity: 0;
      transform: scale(1.15);
    }
  }
</style>
