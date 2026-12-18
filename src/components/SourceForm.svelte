<!-- Añadir o editar una lista (M3U o Xtream Codes). -->
<script lang="ts">
  import Eye from '@lucide/svelte/icons/eye';
  import EyeOff from '@lucide/svelte/icons/eye-off';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Lock from '@lucide/svelte/icons/lock';
  import { untrack } from 'svelte';
  import { api, errorText, type Source } from '../lib/api';
  import { app } from '../lib/store.svelte';
  import { t } from '../lib/i18n.svelte';
  import Modal from './Modal.svelte';

  let { editing }: { editing: Source | null } = $props();

  // Valores iniciales: se copian una vez al abrir.
  const e = untrack(() => editing);
  let xtream = $state(e?.kind === 'xtream');
  let name = $state(e?.name ?? '');
  let location = $state(e?.location ?? '');
  let server = $state(e?.server ?? '');
  let username = $state(e?.username ?? '');
  let password = $state(e?.password ?? '');
  let m3u8 = $state(e?.output === 'm3u8');
  let showPass = $state(false);
  let pasted = $state(false);
  let error = $state<string | null>(null);
  let busy = $state(false);

  async function checkLink() {
    if (!server.includes('get.php')) return;
    const parts = await api.parseXtreamLink(server).catch(() => null);
    if (parts) {
      [server, username, password] = parts;
      pasted = true;
    }
  }

  async function pick() {
    const path = await api.pickM3uFile();
    if (path) location = path;
  }

  async function submit(ev: SubmitEvent) {
    ev.preventDefault();
    error = null;
    busy = true;
    try {
      await app.saveSource({
        editing: e?.id ?? null,
        name,
        xtream,
        location,
        server,
        username,
        password,
        m3u8,
      });
    } catch (err) {
      error = errorText(err);
    } finally {
      busy = false;
    }
  }
</script>

<Modal onclose={() => (app.form = null)} label={e ? t('form.titleEdit') : t('form.titleNew')} width={540}>
  <form onsubmit={submit}>
    <h2>{e ? t('form.titleEdit') : t('form.titleNew')}</h2>

    <div class="segmented" role="radiogroup" aria-label={t('form.type')}>
      <button type="button" role="radio" aria-checked={!xtream} class:on={!xtream} onclick={() => (xtream = false)}>{t('form.m3u')}</button>
      <button type="button" role="radio" aria-checked={xtream} class:on={xtream} onclick={() => (xtream = true)}>{t('form.xtream')}</button>
    </div>

    {#if xtream}
      <label class="field">
        <span>{t('form.server')}</span>
        <input class="input" bind:value={server} onblur={checkLink} oninput={checkLink} placeholder={t('form.serverPh')} spellcheck="false" autocomplete="off" />
        <small class="hint">{pasted ? t('form.pasted') : t('form.pasteHint')}</small>
      </label>
      <div class="two">
        <label class="field">
          <span>{t('form.user')}</span>
          <input class="input" bind:value={username} spellcheck="false" autocomplete="off" />
        </label>
        <label class="field">
          <span>{t('form.pass')}</span>
          <span class="pass">
            <input class="input" type={showPass ? 'text' : 'password'} bind:value={password} spellcheck="false" autocomplete="off" />
            <button type="button" class="eye" onclick={() => (showPass = !showPass)} aria-label={showPass ? t('form.hidePass') : t('form.showPass')}>
              {#if showPass}<EyeOff size={18} />{:else}<Eye size={18} />{/if}
            </button>
          </span>
        </label>
      </div>
      <fieldset class="field">
        <legend>{t('form.format')}</legend>
        <div class="radios">
          <label><input type="radio" name="fmt" checked={!m3u8} onchange={() => (m3u8 = false)} /> {t('form.ts')} <em>{t('form.tsHint')}</em></label>
          <label><input type="radio" name="fmt" checked={m3u8} onchange={() => (m3u8 = true)} /> {t('form.hls')}</label>
        </div>
        <small class="hint">{t('form.formatHint')}</small>
      </fieldset>
    {:else}
      <label class="field">
        <span>{t('form.location')}</span>
        <span class="file">
          <input class="input" bind:value={location} placeholder={t('form.locationPh')} spellcheck="false" autocomplete="off" />
          <button type="button" class="btn secondary small" onclick={pick}><FolderOpen size={16} />{t('form.pickFile')}</button>
        </span>
      </label>
    {/if}

    <label class="field">
      <span>{t('form.name')}</span>
      <input class="input" bind:value={name} placeholder={t('form.namePh')} spellcheck="false" />
    </label>

    {#if error}<p class="error-text" role="alert">{error}</p>{/if}

    <div class="foot">
      {#if e}
        <button type="button" class="btn ghost small del" onclick={() => (app.confirmDelete = e)}>{t('form.delete')}</button>
      {/if}
      <span class="grow"></span>
      <button type="button" class="btn ghost small" onclick={() => (app.form = null)}>{t('form.cancel')}</button>
      <button type="submit" class="btn accent small" disabled={busy}>{t('form.save')}</button>
    </div>
    <p class="privacy"><Lock size={13} />{t('form.privacy')}</p>
  </form>
</Modal>

<style>
  form {
    display: grid;
    gap: 18px;
  }
  h2 {
    font-size: 1.6rem;
    font-weight: 750;
    letter-spacing: -0.015em;
    margin-bottom: 4px;
  }
  .segmented {
    display: grid;
    grid-template-columns: 1fr 1fr;
    padding: 4px;
    border-radius: var(--radius-lg);
    background: #262626;
  }
  .segmented button {
    height: 38px;
    border-radius: 5px;
    font-weight: 650;
    color: var(--text-2);
  }
  .segmented button.on {
    background: #444;
    color: #fff;
  }
  .two {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 14px;
  }
  .pass,
  .file {
    position: relative;
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .pass .input {
    padding-right: 44px;
  }
  .eye {
    position: absolute;
    right: 6px;
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    color: var(--text-2);
  }
  .eye:hover {
    color: #fff;
  }
  .file .btn {
    flex: none;
    height: 46px;
  }
  fieldset {
    border: 0;
    margin: 0;
    padding: 0;
  }
  legend {
    font-size: 0.9rem;
    color: var(--text-2);
    padding: 0;
    margin-bottom: 8px;
  }
  .radios {
    display: flex;
    gap: 24px;
  }
  .radios label {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    cursor: pointer;
  }
  .radios input {
    accent-color: var(--accent);
    width: 16px;
    height: 16px;
  }
  em {
    font-style: normal;
    color: var(--text-3);
    font-size: 0.85rem;
  }
  .foot {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 6px;
  }
  .grow {
    flex: 1;
  }
  .del {
    color: var(--danger);
    padding-left: 0;
  }
  .privacy {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 0.8rem;
    color: var(--text-3);
  }
</style>
