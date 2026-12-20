<!--
  PIN del control parental: pedirlo antes de elegir categorías, ponerlo,
  cambiarlo o quitarlo. La app solo guarda una huella del PIN, no el PIN.
-->
<script lang="ts">
  import { api, errorText } from '../lib/api';
  import { app, type PinMode } from '../lib/store.svelte';
  import { t } from '../lib/i18n.svelte';
  import Modal from './Modal.svelte';

  let { mode }: { mode: PinMode } = $props();

  const TITLE = { ask: 'pin.ask', set: 'pin.setTitle', change: 'pin.changeTitle', remove: 'pin.removeTitle' } as const;
  const needsCurrent = $derived(mode !== 'set');
  const needsNew = $derived(mode === 'set' || mode === 'change');

  let current = $state('');
  let next = $state('');
  let repeat = $state('');
  let error = $state('');
  let busy = $state(false);

  const digits = (v: string) => v.replace(/\D/g, '').slice(0, 8);
  const ready = $derived(
    (!needsCurrent || current.length >= 4) && (!needsNew || (next.length >= 4 && repeat.length >= 4)),
  );

  function close() {
    app.pinDialog = null;
  }

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    if (!ready || busy) return;
    // Se copia: al cerrar la ventana deja de valer.
    const m = mode;
    error = '';
    if ((m === 'set' || m === 'change') && next !== repeat) {
      error = t('pin.mismatch');
      return;
    }
    busy = true;
    try {
      if (m === 'ask') {
        if (!(await api.checkPin(current))) {
          error = t('pin.wrong');
          current = '';
          return;
        }
        app.pin = current;
        close();
        app.chooserOpen = true;
        return;
      }
      await api.setPin(m === 'set' ? null : current, m === 'remove' ? null : next);
      app.init = { ...app.init!, hasPin: m !== 'remove' };
      app.pin = m === 'remove' ? null : next;
      close();
      app.toast(t(m === 'remove' ? 'pin.removed' : 'pin.saved'));
    } catch (err) {
      error = errorText(err);
    } finally {
      busy = false;
    }
  }
</script>

<Modal onclose={close} label={t(TITLE[mode])} width={400}>
  <h2>{t(TITLE[mode])}</h2>
  {#if mode === 'ask'}<p class="hint">{t('pin.askHint')}</p>{/if}
  <form onsubmit={submit}>
    {#if needsCurrent}
      <label class="field">
        <span>{mode === 'ask' ? 'PIN' : t('pin.current')}</span>
        <input
          class="input pin"
          type="password"
          inputmode="numeric"
          autocomplete="off"
          value={current}
          oninput={(e) => (current = e.currentTarget.value = digits(e.currentTarget.value))}
        />
      </label>
    {/if}
    {#if needsNew}
      <label class="field">
        <span>{t('pin.new')}</span>
        <input
          class="input pin"
          type="password"
          inputmode="numeric"
          autocomplete="new-password"
          value={next}
          oninput={(e) => (next = e.currentTarget.value = digits(e.currentTarget.value))}
        />
      </label>
      <label class="field">
        <span>{t('pin.repeat')}</span>
        <input
          class="input pin"
          type="password"
          inputmode="numeric"
          autocomplete="new-password"
          value={repeat}
          oninput={(e) => (repeat = e.currentTarget.value = digits(e.currentTarget.value))}
        />
      </label>
    {/if}
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    <div class="foot">
      <button type="button" class="btn ghost small" onclick={close}>{t('form.cancel')}</button>
      <button class="btn small" class:primary={mode !== 'remove'} class:danger={mode === 'remove'} disabled={!ready || busy}>
        {mode === 'remove' ? t('parental.pinRemove') : t('pin.ok')}
      </button>
    </div>
  </form>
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
  form {
    display: grid;
    gap: 14px;
    margin-top: 18px;
  }
  .field {
    display: grid;
    gap: 6px;
    font-size: 0.9rem;
    color: var(--text-2);
  }
  .pin {
    font-size: 1.3rem;
    letter-spacing: 0.4em;
    font-variant-numeric: tabular-nums;
  }
  .error {
    color: #ffb4b6;
  }
  .foot {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 6px;
  }
</style>
