<!-- Poner la versión nueva: descarga con progreso y se vuelve a abrir. -->
<script lang="ts">
  import { untrack } from 'svelte';
  import { api, errorText, onUpdateProgress, type Update } from '../lib/api';
  import { app } from '../lib/store.svelte';
  import { t } from '../lib/i18n.svelte';
  import Modal from './Modal.svelte';

  let { update }: { update: Update } = $props();

  const version = untrack(() => update.version);
  let phase = $state<'ask' | 'downloading' | 'restarting'>('ask');
  let done = $state(0);
  let total = $state(0);
  let error = $state<string | null>(null);

  const percent = $derived(total ? Math.floor((done / total) * 100) : 0);
  const mb = (bytes: number) => Math.round(bytes / 1_000_000);

  $effect(() => {
    const stop = onUpdateProgress((p) => {
      done = p.done;
      total = p.total;
    });
    return () => void stop.then((off) => off());
  });

  async function start() {
    error = null;
    done = total = 0;
    phase = 'downloading';
    try {
      if (!(await api.updateDownload(version))) return;
      phase = 'restarting';
      await app.applyUpdate();
    } catch (e) {
      error = errorText(e);
      phase = 'ask';
    }
  }

  function close() {
    if (phase === 'restarting') return;
    if (phase === 'downloading') api.updateCancel();
    app.updateOpen = false;
  }
</script>

<Modal onclose={close} label={t('update.title', { v: version })} width={480}>
  <h2>{t('update.title', { v: version })}</h2>
  {#if phase === 'ask'}
    <p>{t('update.body')}</p>
    {#if error}<p class="error-text" role="alert">{error}</p>{/if}
    <div class="foot">
      <button class="link" onclick={() => app.openUpdatePage()}>{error ? t('update.manual') : t('update.notes')}</button>
      <span class="grow"></span>
      <button class="btn ghost small" onclick={close}>{t('update.later')}</button>
      <button class="btn accent small" onclick={start}>{error ? t('error.retry') : t('update.install')}</button>
    </div>
  {:else}
    <p aria-live="polite">
      {phase === 'restarting' ? t('update.restarting') : t('update.downloading')}
    </p>
    <div class="bar" role="progressbar" aria-label={t('update.downloading')} aria-valuemin="0" aria-valuemax="100" aria-valuenow={percent}>
      <i style="width:{percent}%"></i>
    </div>
    <div class="foot">
      <span class="amount">{total ? t('update.amount', { a: mb(done), b: mb(total) }) : ''}</span>
      <span class="grow"></span>
      {#if phase === 'downloading'}
        <button class="btn ghost small" onclick={close}>{t('form.cancel')}</button>
      {/if}
    </div>
  {/if}
</Modal>

<style>
  h2 {
    font-size: 1.35rem;
    font-weight: 750;
    padding-right: 30px;
  }
  p {
    margin-top: 10px;
    color: var(--text-2);
  }
  .error-text {
    margin-top: 14px;
  }
  .bar {
    height: 6px;
    margin-top: 20px;
    border-radius: 3px;
    background: #3a3a3a;
    overflow: hidden;
  }
  .bar i {
    display: block;
    height: 100%;
    border-radius: 3px;
    background: var(--accent);
    transition: width 0.15s linear;
  }
  .foot {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 38px;
    margin-top: 24px;
  }
  .grow {
    flex: 1;
  }
  .amount {
    color: var(--text-2);
    font-size: 0.9rem;
    font-variant-numeric: tabular-nums;
  }
  .link {
    color: var(--text-2);
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  .link:hover {
    color: #fff;
  }
</style>
