<!-- Ajustes: idioma, imágenes, listas, reproductor, conexión y atajos. -->
<script lang="ts">
  import Plus from '@lucide/svelte/icons/plus';
  import CircleCheck from '@lucide/svelte/icons/circle-check';
  import CircleAlert from '@lucide/svelte/icons/circle-alert';
  import Download from '@lucide/svelte/icons/download';
  import EyeOff from '@lucide/svelte/icons/eye-off';
  import Lock from '@lucide/svelte/icons/lock';
  import { api, type PlayerChoice } from '../lib/api';
  import { app } from '../lib/store.svelte';
  import { i18n, systemLang, t, type LangSetting, type TextKey } from '../lib/i18n.svelte';
  import Modal from './Modal.svelte';
  import Avatar from './Avatar.svelte';

  const init = app.init!;
  let player = $state<PlayerChoice>(init.player);
  let playerPath = $state(init.playerPath);
  let userAgent = $state(init.userAgent);
  let detected = $state(init.detected);
  let checkUpdates = $state(init.checkUpdates);
  /** Resultado de «Buscar ahora». */
  let checked = $state<'none' | 'checking' | 'latest' | 'failed'>('none');

  const langs: [LangSetting, string][] = $derived([
    ['auto', t('settings.langAuto', { lang: t(systemLang() === 'es' ? 'lang.es' : 'lang.en') })],
    ['es', 'Español'],
    ['en', 'English'],
  ]);
  const choices: PlayerChoice[] = ['Auto', 'Mpv', 'Vlc', 'Custom'];

  const found = $derived(
    [detected.mpv && 'mpv', detected.vlc && 'VLC'].filter(Boolean).join(', '),
  );

  const keys: [string, TextKey][] = [
    ['Espacio / K', 'keys.space'],
    ['← →', 'keys.arrows'],
    ['↑ ↓', 'keys.updown'],
    ['M', 'keys.m'],
    ['F', 'keys.f'],
    ['C', 'keys.c'],
    ['RePág / AvPág', 'keys.pages'],
    ['Retroceso', 'keys.backspace'],
    ['Esc', 'keys.esc'],
    ['/', 'keys.slash'],
  ];
  const keyLabel = (k: string) =>
    i18n.lang === 'en' ? k.replace('Espacio', 'Space').replace('RePág / AvPág', 'PgUp / PgDn').replace('Retroceso', 'Backspace') : k;

  function setPlayer(v: PlayerChoice) {
    player = v;
    api.updateSettings({ player: v });
    if (init) app.init = { ...app.init!, player: v };
  }
  function savePath() {
    api.updateSettings({ playerPath });
    app.init = { ...app.init!, playerPath };
  }
  function saveUa() {
    api.updateSettings({ userAgent });
    if (!userAgent.trim()) userAgent = init.defaultUserAgent;
    app.init = { ...app.init!, userAgent };
  }
  function setLogos(v: boolean) {
    app.showLogos = v;
    api.updateSettings({ showLogos: v });
  }
  async function detect() {
    detected = await api.detectPlayers();
  }
  function setCheckUpdates(v: boolean) {
    checkUpdates = v;
    api.updateSettings({ checkUpdates: v });
    app.init = { ...app.init!, checkUpdates: v };
  }
  async function checkNow() {
    checked = 'checking';
    try {
      const u = await api.checkUpdate();
      app.update = u;
      checked = u ? 'none' : 'latest';
    } catch {
      checked = 'failed';
    }
  }
</script>

<Modal onclose={() => (app.settingsOpen = false)} label={t('settings.title')} width={680}>
  <h2>{t('settings.title')}</h2>

  <section>
    <h3>{t('settings.language')}</h3>
    <div class="segmented" role="radiogroup" aria-label={t('settings.language')}>
      {#each langs as [value, label]}
        <button role="radio" aria-checked={app.langSetting === value} class:on={app.langSetting === value} onclick={() => app.setLang(value)}>{label}</button>
      {/each}
    </div>
  </section>

  <section>
    <h3>{t('settings.images')}</h3>
    <label class="switch">
      <input type="checkbox" checked={app.showLogos} onchange={(e) => setLogos(e.currentTarget.checked)} />
      <span class="track"><span class="thumb"></span></span>
      <span>
        <span class="label">{t('settings.showLogos')}</span>
        <small class="hint">{t('settings.showLogosHint')}</small>
      </span>
    </label>
  </section>

  <section>
    <h3>{t('settings.lists')}</h3>
    {#if app.sources.length === 0}
      <p class="hint">{t('settings.noLists')}</p>
    {/if}
    <ul class="lists">
      {#each app.sources as s (s.id)}
        <li>
          <Avatar id={s.id} name={s.name} size={34} />
          <span class="src">
            <strong>{s.name}</strong>
            <small>{s.kind === 'xtream' ? t('form.xtream') : t('form.m3u')}</small>
          </span>
          {#if s.id === app.activeId}
            <span class="in-use">{t('settings.inUse')}</span>
          {:else}
            <button class="btn ghost small" onclick={() => { app.settingsOpen = false; app.selectSource(s.id); }}>{t('settings.use')}</button>
          {/if}
          <button class="btn ghost small" onclick={() => (app.form = { editing: s })}>{t('settings.edit')}</button>
          <button class="btn ghost small danger-text" onclick={() => (app.confirmDelete = s)}>{t('settings.delete')}</button>
        </li>
      {/each}
    </ul>
    <button class="btn secondary small add" onclick={() => (app.form = { editing: null })}><Plus size={16} />{t('menu.add')}</button>
  </section>

  <section>
    <h3>{t('settings.parental')}</h3>
    {#if !app.lib}
      <p class="hint">{t('parental.needList')}</p>
    {:else}
      <p class="hint row">
        <EyeOff size={17} />
        <span class="grow">{app.hidden.size ? t('parental.hiddenCount', { n: app.hidden.size }) : t('parental.none')}</span>
        <button class="btn secondary small" onclick={() => app.openChooser()}>{t('parental.choose')}</button>
      </p>
      <p class="hint row">
        <Lock size={17} />
        <span class="grow">{app.init?.hasPin ? t('parental.pinOn') : t('parental.pinOff')}</span>
        {#if app.init?.hasPin}
          <button class="btn ghost small" onclick={() => (app.pinDialog = 'change')}>{t('parental.pinChange')}</button>
          <button class="btn ghost small danger-text" onclick={() => (app.pinDialog = 'remove')}>{t('parental.pinRemove')}</button>
        {:else}
          <button class="btn ghost small" onclick={() => (app.pinDialog = 'set')}>{t('parental.pinSet')}</button>
        {/if}
      </p>
    {/if}
  </section>

  <section>
    <h3>{t('settings.player')}</h3>
    {#if init.engine.ok}
      <p class="status ok"><CircleCheck size={18} />{t('settings.engineOk', { v: init.engine.version ?? '' })}</p>
    {:else}
      <p class="status bad"><CircleAlert size={18} />{init.engine.error}</p>
    {/if}
    <div class="field">
      <span>{t('settings.external')}</span>
      <select class="input" value={player} onchange={(e) => setPlayer(e.currentTarget.value as PlayerChoice)}>
        {#each choices as c}
          <option value={c}>{t(`settings.choice.${c}` as TextKey)}</option>
        {/each}
      </select>
      <small class="hint">{t('settings.externalHint')}</small>
    </div>
    {#if player === 'Custom'}
      <label class="field">
        <span>{t('settings.customPath')}</span>
        <input class="input" bind:value={playerPath} onblur={savePath} placeholder={t('settings.customPathPh')} spellcheck="false" />
      </label>
    {:else}
      <p class="hint row">
        {found ? t('settings.found', { list: found }) : t('settings.notFound')}
        <button class="link" onclick={detect}>{t('settings.detect')}</button>
      </p>
    {/if}
  </section>

  <section>
    <h3>{t('settings.network')}</h3>
    <label class="field">
      <span>{t('settings.userAgent')}</span>
      <span class="ua">
        <input class="input" bind:value={userAgent} onblur={saveUa} spellcheck="false" />
        <button class="btn ghost small" onclick={() => { userAgent = init.defaultUserAgent; saveUa(); }}>{t('settings.reset')}</button>
      </span>
      <small class="hint">{t('settings.userAgentHint')}</small>
    </label>
  </section>

  <section>
    <h3>{t('settings.shortcuts')}</h3>
    <dl class="keys">
      {#each keys as [k, label]}
        <dt><kbd>{keyLabel(k)}</kbd></dt>
        <dd>{t(label)}</dd>
      {/each}
    </dl>
  </section>

  <section class="about">
    <h3>{t('settings.about')}</h3>
    <p class="hint">{t('settings.version', { v: init.version })}</p>
    {#if app.update}
      <p class="update">
        <span>{t('update.available', { v: app.update.version })}</span>
        <button class="btn accent small" onclick={() => app.openUpdate()}><Download size={16} />{app.update.canInstall ? t('update.install') : t('update.download')}</button>
      </p>
    {/if}
    <label class="switch">
      <input type="checkbox" checked={checkUpdates} onchange={(e) => setCheckUpdates(e.currentTarget.checked)} />
      <span class="track"><span class="thumb"></span></span>
      <span>
        <span class="label">{t('update.check')}</span>
        <small class="hint">{t('update.checkHint')}</small>
      </span>
    </label>
    <p class="hint row">
      <button class="link" onclick={checkNow} disabled={checked === 'checking'}>{t('update.checkNow')}</button>
      {#if checked === 'latest'}<span>{t('update.upToDate')}</span>{/if}
      {#if checked === 'failed'}<span class="bad-text">{t('update.failed')}</span>{/if}
    </p>
  </section>

  <div class="foot">
    <button class="btn accent small" onclick={() => (app.settingsOpen = false)}>{t('settings.done')}</button>
  </div>
</Modal>

<style>
  h2 {
    font-size: 1.6rem;
    font-weight: 750;
    letter-spacing: -0.015em;
  }
  section {
    display: grid;
    gap: 12px;
    padding: 22px 0;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  }
  h3 {
    font-size: 1.02rem;
    font-weight: 700;
  }
  .segmented {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    padding: 4px;
    width: fit-content;
    border-radius: var(--radius-lg);
    background: #262626;
  }
  .segmented button {
    height: 36px;
    padding: 0 16px;
    border-radius: 5px;
    font-weight: 600;
    color: var(--text-2);
  }
  .segmented button.on {
    background: #444;
    color: #fff;
  }

  .switch {
    display: flex;
    align-items: flex-start;
    gap: 14px;
    cursor: pointer;
  }
  .switch input {
    position: absolute;
    opacity: 0;
  }
  .track {
    position: relative;
    flex: none;
    width: 42px;
    height: 24px;
    margin-top: 1px;
    border-radius: 12px;
    background: #4a4a4a;
    transition: background-color 0.2s;
  }
  .thumb {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: #fff;
    transition: transform 0.2s var(--ease);
  }
  .switch input:checked + .track {
    background: var(--accent);
  }
  .switch input:checked + .track .thumb {
    transform: translateX(18px);
  }
  .switch input:focus-visible + .track {
    outline: 2px solid var(--accent-hi);
    outline-offset: 2px;
  }
  .label {
    display: block;
  }

  .lists {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 6px;
  }
  .lists li {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 8px 8px 10px;
    border-radius: var(--radius);
    background: #222;
  }
  .src {
    flex: 1;
    min-width: 0;
    display: grid;
  }
  .src strong {
    font-weight: 650;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .src small {
    color: var(--text-3);
    font-size: 0.8rem;
  }
  .in-use {
    font-size: 0.82rem;
    font-weight: 700;
    color: var(--accent-hi);
    padding: 0 14px;
  }
  .danger-text {
    color: var(--danger);
  }
  .add {
    width: fit-content;
  }

  .status {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    font-size: 0.92rem;
  }
  .status :global(svg) {
    flex: none;
    margin-top: 2px;
  }
  .status.ok {
    color: var(--ok);
  }
  .status.bad {
    color: #ffb4b6;
  }
  select.input {
    width: fit-content;
    min-width: 260px;
  }
  .row {
    display: flex;
    gap: 12px;
    align-items: center;
  }
  .row + .row {
    margin-top: 10px;
  }
  .grow {
    flex: 1;
  }
  .link {
    color: var(--accent-hi);
    font-weight: 600;
  }
  .link:hover {
    text-decoration: underline;
  }
  .ua {
    display: flex;
    gap: 8px;
  }

  .keys {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 8px 18px;
    margin: 0;
    align-items: center;
  }
  dt {
    justify-self: start;
  }
  dd {
    margin: 0;
    color: var(--text-2);
  }
  kbd {
    display: inline-block;
    min-width: 28px;
    padding: 3px 8px;
    border-radius: 4px;
    background: #2e2e2e;
    border-bottom: 2px solid #1a1a1a;
    font: inherit;
    font-size: 0.85rem;
    font-weight: 650;
    text-align: center;
  }
  .about {
    border-bottom: 0;
  }
  .update {
    display: flex;
    align-items: center;
    gap: 14px;
    font-weight: 650;
    color: var(--accent-hi);
  }
  .bad-text {
    color: #ffb4b6;
  }
  .foot {
    display: flex;
    justify-content: flex-end;
  }
</style>
