<!--
  Audio y subtítulos: el botón de los controles y el panel que abre, con el
  idioma del audio (si hay más de uno) y los subtítulos (o ninguno).
-->
<script lang="ts">
  import Captions from '@lucide/svelte/icons/captions';
  import Check from '@lucide/svelte/icons/check';
  import { api, type Track } from '../lib/api';
  import { app } from '../lib/store.svelte';
  import { t } from '../lib/i18n.svelte';
  import { trackLabels } from './tracks';

  let { open = $bindable(false) }: { open?: boolean } = $props();

  const s = $derived(app.status);
  const subs = $derived(trackLabels(s?.subtitles ?? []));
  const audio = $derived(trackLabels(s?.audioTracks ?? []));
  let root = $state<HTMLDivElement>();

  function pickSub(track: Track | null) {
    app.trackPrefs.subtitle = track ? (subs.find((x) => x.id === track.id)?.label ?? null) : null;
    api.playerSubtitle(track?.id ?? -1);
  }

  function pickAudio(track: Track) {
    app.trackPrefs.audio = audio.find((x) => x.id === track.id)?.label;
    api.playerAudioTrack(track.id);
  }

  function outside(e: MouseEvent) {
    if (open && root && !root.contains(e.target as Node)) open = false;
  }
</script>

<svelte:window onmousedown={outside} />

<div class="tracks" bind:this={root}>
  <button
    class="icon-btn"
    class:on={(s?.subtitle ?? -1) >= 0}
    onclick={() => (open = !open)}
    aria-expanded={open}
    aria-haspopup="dialog"
    aria-label={t('player.tracks')}
    title={t('player.tracks')}
  >
    <Captions size={30} />
  </button>

  {#if open}
    <div class="panel" role="dialog" aria-label={t('player.tracks')}>
      {#if audio.length > 1}
        <section>
          <h3>{t('player.audio')}</h3>
          <ul>
            {#each audio as a (a.id)}
              <li>
                <button class:sel={s?.audioTrack === a.id} aria-pressed={s?.audioTrack === a.id} onclick={() => pickAudio(a)}>
                  <span class="mark">{#if s?.audioTrack === a.id}<Check size={18} />{/if}</span>{a.label}
                </button>
              </li>
            {/each}
          </ul>
        </section>
      {/if}
      <section>
        <h3>{t('player.subtitles')}</h3>
        <ul>
          <li>
            <button class:sel={(s?.subtitle ?? -1) < 0} aria-pressed={(s?.subtitle ?? -1) < 0} onclick={() => pickSub(null)}>
              <span class="mark">{#if (s?.subtitle ?? -1) < 0}<Check size={18} />{/if}</span>{t('player.subtitlesOff')}
            </button>
          </li>
          {#each subs as sub (sub.id)}
            <li>
              <button class:sel={s?.subtitle === sub.id} aria-pressed={s?.subtitle === sub.id} onclick={() => pickSub(sub)}>
                <span class="mark">{#if s?.subtitle === sub.id}<Check size={18} />{/if}</span>{sub.label}
              </button>
            </li>
          {/each}
        </ul>
      </section>
    </div>
  {/if}
</div>

<style>
  .tracks {
    position: relative;
  }
  .icon-btn {
    position: relative;
    display: grid;
    place-items: center;
    width: 52px;
    height: 52px;
    color: #fff;
    border-radius: 50%;
    transition: transform 0.15s var(--ease);
  }
  .icon-btn:hover {
    transform: scale(1.18);
  }
  /* Con subtítulos puestos, una raya bajo el icono. */
  .icon-btn.on::after {
    content: '';
    position: absolute;
    bottom: 8px;
    width: 22px;
    height: 2px;
    border-radius: 1px;
    background: var(--accent-hi);
  }

  .panel {
    position: absolute;
    right: -10px;
    bottom: calc(100% + 12px);
    display: flex;
    gap: 8px;
    max-height: 60vh;
    padding: 18px 10px 14px;
    background: rgba(20, 20, 20, 0.96);
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: var(--radius-lg);
    box-shadow: 0 18px 50px rgba(0, 0, 0, 0.6);
    overflow: hidden;
  }
  section {
    display: flex;
    flex-direction: column;
    min-width: 200px;
    max-width: 280px;
  }
  section + section {
    border-left: 1px solid rgba(255, 255, 255, 0.1);
    padding-left: 8px;
  }
  h3 {
    margin: 0 14px 10px;
    font-size: 1.15rem;
    font-weight: 700;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    overflow-y: auto;
  }
  li button {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 8px 14px 8px 10px;
    text-align: left;
    font-size: 0.98rem;
    color: var(--text-2);
    border-radius: var(--radius);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  li button:hover,
  li button:focus-visible {
    color: #fff;
    background: rgba(255, 255, 255, 0.08);
    outline: none;
  }
  li button.sel {
    color: #fff;
    font-weight: 650;
  }
  .mark {
    display: grid;
    place-items: center;
    width: 20px;
    flex: none;
    color: #fff;
  }
</style>
