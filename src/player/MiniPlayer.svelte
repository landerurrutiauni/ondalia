<!-- Vista previa de un canal en TV en directo. Doble clic: verlo en grande. -->
<script lang="ts">
  import Maximize2 from '@lucide/svelte/icons/maximize-2';
  import Volume2 from '@lucide/svelte/icons/volume-2';
  import VolumeX from '@lucide/svelte/icons/volume-x';
  import { app } from '../lib/store.svelte';
  import { t } from '../lib/i18n.svelte';
  import VideoHole from '../components/VideoHole.svelte';
  import StatusLayer from './StatusLayer.svelte';
</script>

<div class="mini">
  <VideoHole active={app.layout === 'mini'}>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="surface" ondblclick={() => (app.layout = 'large')}></div>
  </VideoHole>
  <StatusLayer compact />
  <div class="bar">
    <span class="live"><i></i>{t('live')}</span>
    <span class="grow"></span>
    <button
      class="icon"
      onclick={() => app.setVolume(app.volume, !app.muted)}
      aria-label={app.muted ? t('player.unmute') : t('player.mute')}
      title={app.muted ? t('player.unmute') : t('player.mute')}
    >
      {#if app.muted}<VolumeX size={20} />{:else}<Volume2 size={20} />{/if}
    </button>
    <button class="icon" onclick={() => (app.layout = 'large')} aria-label={t('live.big')} title={t('live.big')}>
      <Maximize2 size={20} />
    </button>
  </div>
</div>

<style>
  .mini {
    position: relative;
    width: 100%;
    height: 100%;
  }
  .surface {
    position: absolute;
    inset: 0;
  }
  .bar {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    z-index: 4;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 28px 10px 8px 14px;
    background: linear-gradient(to top, rgba(0, 0, 0, 0.75), transparent);
    opacity: 0;
    transition: opacity 0.2s;
  }
  .mini:hover .bar,
  .bar:focus-within {
    opacity: 1;
  }
  .grow {
    flex: 1;
  }
  .live {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    font-size: 0.85rem;
    font-weight: 700;
  }
  .live i {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--live);
  }
  .icon {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 50%;
    color: #fff;
  }
  .icon:hover {
    background: rgba(255, 255, 255, 0.14);
  }
</style>
