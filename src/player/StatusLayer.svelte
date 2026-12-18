<!--
  Lo que se ve encima del vídeo según el estado: conectando, el canal ha
  fallado (con el motivo) o el vídeo ha terminado.
-->
<script lang="ts">
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import ExternalLink from '@lucide/svelte/icons/external-link';
  import RotateCcw from '@lucide/svelte/icons/rotate-ccw';
  import SkipForward from '@lucide/svelte/icons/skip-forward';
  import { api } from '../lib/api';
  import { app } from '../lib/store.svelte';
  import { t } from '../lib/i18n.svelte';
  import Spinner from './Spinner.svelte';

  let { compact = false }: { compact?: boolean } = $props();
  const s = $derived(app.status);
</script>

{#if s}
  {#if s.phase === 'connecting' || (s.phase === 'playing' && s.buffering && !s.paused)}
    <div class="center" aria-live="polite">
      <Spinner size={compact ? 44 : 72} />
      {#if s.phase === 'connecting'}<p class="sub">{t('player.connecting')}</p>{/if}
    </div>
  {:else if s.phase === 'failed'}
    <div class="center">
      <div class="card" class:compact role="alert">
        <h3>{t('player.failed')}</h3>
        <p class="msg">{s.message}</p>
        {#if s.checking}
          <p class="checking"><Spinner size={16} /> {t('player.checking')}</p>
        {/if}
        <div class="actions">
          <button class="btn primary small" onclick={() => api.playerRetry()}>
            <RefreshCw size={16} />{t('player.retry')}
          </button>
          <button class="btn secondary small" onclick={() => app.openExternal()}>
            <ExternalLink size={16} />{t('player.external')}
          </button>
          {#if !compact}
            <button class="btn ghost small" onclick={() => app.closePlayer()}>{t('player.close')}</button>
          {/if}
        </div>
      </div>
    </div>
  {:else if s.phase === 'ended'}
    <div class="center">
      <div class="card" class:compact>
        <h3>{t('player.ended')}</h3>
        <div class="actions">
          {#if app.nextEpisode}
            <button class="btn primary small" onclick={() => app.playNextEpisode()}>
              <SkipForward size={16} fill="currentColor" />{t('player.nextEpisode')}
            </button>
          {/if}
          <button class="btn {app.nextEpisode ? 'secondary' : 'primary'} small" onclick={() => api.playerRetry()}>
            <RotateCcw size={16} />{t('player.replay')}
          </button>
          <button class="btn ghost small" onclick={() => app.closePlayer()}>{t('player.close')}</button>
        </div>
      </div>
    </div>
  {/if}
{/if}

<style>
  .center {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    align-content: center;
    gap: 14px;
    pointer-events: none;
    z-index: 3;
  }
  .center > :global(*) {
    pointer-events: auto;
  }
  .sub {
    color: rgba(255, 255, 255, 0.8);
    font-size: 0.95rem;
    text-shadow: 0 1px 6px rgba(0, 0, 0, 0.8);
  }
  .card {
    width: min(520px, calc(100% - 40px));
    padding: 26px 28px 24px;
    background: rgba(20, 20, 20, 0.94);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: var(--radius-lg);
    box-shadow: 0 20px 60px rgba(0, 0, 0, 0.6);
  }
  .card.compact {
    padding: 16px 18px;
    width: calc(100% - 28px);
  }
  h3 {
    font-size: 1.25rem;
    font-weight: 750;
  }
  .compact h3 {
    font-size: 1rem;
  }
  .msg {
    margin-top: 8px;
    color: var(--text-2);
    line-height: 1.45;
    user-select: text;
  }
  .compact .msg {
    font-size: 0.88rem;
  }
  .checking {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 10px;
    font-size: 0.85rem;
    color: var(--text-3);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    margin-top: 18px;
  }
  .compact .actions {
    margin-top: 12px;
    gap: 8px;
  }
  .compact .actions :global(.btn.small) {
    height: 32px;
    padding: 0 12px;
    font-size: 0.85rem;
  }
</style>
