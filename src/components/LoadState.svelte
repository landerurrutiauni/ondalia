<!-- Cargando la lista, o por qué no se ha podido cargar. -->
<script lang="ts">
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import Pencil from '@lucide/svelte/icons/pencil';
  import { app } from '../lib/store.svelte';
  import { t } from '../lib/i18n.svelte';
  import Spinner from '../player/Spinner.svelte';
  import Empty from './Empty.svelte';

  const name = $derived(app.activeSource?.name ?? '');
</script>

{#if app.loading}
  <div class="loading" aria-live="polite">
    <Spinner size={64} />
    <p class="title">{t('loading.list', { name })}</p>
    <p class="hint">{t('loading.hint')}</p>
  </div>
{:else if app.loadError}
  <Empty title={t('error.loadTitle', { name })} body={app.loadError}>
    <div class="actions">
      <button class="btn primary small" onclick={() => app.reload()}><RefreshCw size={16} />{t('error.retry')}</button>
      {#if app.activeSource}
        <button class="btn secondary small" onclick={() => (app.form = { editing: app.activeSource })}><Pencil size={16} />{t('error.edit')}</button>
      {/if}
    </div>
  </Empty>
{/if}

<style>
  .loading {
    height: 100%;
    display: grid;
    place-content: center;
    justify-items: center;
    gap: 12px;
    text-align: center;
  }
  .title {
    margin-top: 14px;
    font-size: 1.25rem;
    font-weight: 700;
  }
  .actions {
    display: flex;
    gap: 10px;
    margin-top: 10px;
  }
</style>
