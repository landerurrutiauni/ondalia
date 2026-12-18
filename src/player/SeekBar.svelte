<!-- Barra de progreso: clic o arrastre para saltar; muestra el tiempo restante. -->
<script lang="ts">
  import { api } from '../lib/api';
  import { app } from '../lib/store.svelte';
  import { t } from '../lib/i18n.svelte';
  import { fmtTime } from '../lib/time';

  const time = $derived(app.status?.time ?? 0);
  const length = $derived(app.status?.length ?? 0);

  let rail: HTMLDivElement;
  let dragging = $state<number | null>(null);
  let hover = $state<number | null>(null);

  const pos = $derived(dragging ?? (length > 0 ? time / length : 0));

  function frac(e: PointerEvent): number {
    const r = rail.getBoundingClientRect();
    return Math.min(1, Math.max(0, (e.clientX - r.left) / r.width));
  }

  function down(e: PointerEvent) {
    if (!length) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    dragging = frac(e);
  }
  function move(e: PointerEvent) {
    hover = frac(e);
    if (dragging !== null) dragging = frac(e);
  }
  function up() {
    if (dragging === null) return;
    api.playerSeek(Math.round(dragging * length), false);
    dragging = null;
  }
  function key(e: KeyboardEvent) {
    if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
      e.preventDefault();
      e.stopPropagation();
      api.playerSeek(e.key === 'ArrowLeft' ? -10_000 : 10_000, true);
    }
  }
</script>

<div class="seek">
  <div
    class="hit"
    class:active={dragging !== null}
    role="slider"
    tabindex="0"
    aria-label={t('player.seek')}
    aria-valuemin={0}
    aria-valuemax={Math.round(length / 1000)}
    aria-valuenow={Math.round(time / 1000)}
    aria-valuetext={fmtTime(time)}
    onpointerdown={down}
    onpointermove={move}
    onpointerup={up}
    onpointercancel={() => (dragging = null)}
    onpointerleave={() => (hover = null)}
    onkeydown={key}
  >
    <div class="rail" bind:this={rail}>
      {#if hover !== null}<div class="ghost" style="width:{hover * 100}%"></div>{/if}
      <div class="fill" style="width:{pos * 100}%"></div>
      <div class="knob" style="left:{pos * 100}%"></div>
    </div>
    {#if hover !== null && length}
      <span class="tip" style="left:{hover * 100}%">{fmtTime(hover * length)}</span>
    {/if}
  </div>
  <span class="left">{fmtTime(Math.max(0, length - (dragging !== null ? dragging * length : time)))}</span>
</div>

<style>
  .seek {
    display: flex;
    align-items: center;
    gap: 18px;
  }
  .hit {
    position: relative;
    flex: 1;
    height: 26px;
    display: flex;
    align-items: center;
    cursor: pointer;
    touch-action: none;
  }
  .rail {
    position: relative;
    width: 100%;
    height: 4px;
    background: rgba(255, 255, 255, 0.28);
    transition: height 0.12s;
  }
  .hit:hover .rail,
  .hit.active .rail {
    height: 7px;
  }
  .ghost {
    position: absolute;
    inset: 0 auto 0 0;
    background: rgba(255, 255, 255, 0.32);
  }
  .fill {
    position: absolute;
    inset: 0 auto 0 0;
    background: var(--accent);
  }
  .knob {
    position: absolute;
    top: 50%;
    width: 16px;
    height: 16px;
    margin: -8px 0 0 -8px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 0 4px rgba(159, 69, 245, 0.28);
    transform: scale(0.75);
    transition: transform 0.12s;
  }
  .hit:hover .knob,
  .hit.active .knob,
  .hit:focus-visible .knob {
    transform: scale(1.15);
  }
  .tip {
    position: absolute;
    bottom: 26px;
    transform: translateX(-50%);
    padding: 3px 8px;
    border-radius: 3px;
    background: rgba(20, 20, 20, 0.92);
    font-size: 0.85rem;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    pointer-events: none;
  }
  .left {
    min-width: 60px;
    text-align: right;
    font-size: 0.98rem;
    font-variant-numeric: tabular-nums;
  }
</style>
