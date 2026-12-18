<!-- Confirmar antes de eliminar una lista. -->
<script lang="ts">
  import type { Source } from '../lib/api';
  import { app } from '../lib/store.svelte';
  import { t } from '../lib/i18n.svelte';
  import Modal from './Modal.svelte';

  let { source }: { source: Source } = $props();
</script>

<Modal onclose={() => (app.confirmDelete = null)} label={t('confirm.deleteTitle', { name: source.name })} width={460}>
  <h2>{t('confirm.deleteTitle', { name: source.name })}</h2>
  <p>{t('confirm.deleteBody')}</p>
  <div class="foot">
    <button class="btn ghost small" onclick={() => (app.confirmDelete = null)}>{t('form.cancel')}</button>
    <button class="btn danger small" onclick={() => app.deleteSource(source)}>{t('confirm.delete')}</button>
  </div>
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
  .foot {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 24px;
  }
</style>
