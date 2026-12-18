<!-- Ventana modal: fondo oscurecido, cierre con Esc o clic fuera. -->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import X from '@lucide/svelte/icons/x';
  import { t } from '../lib/i18n.svelte';

  let {
    onclose,
    label,
    width = 560,
    flush = false,
    children,
  }: {
    onclose: () => void;
    label: string;
    width?: number;
    flush?: boolean;
    children: Snippet;
  } = $props();

  let panel: HTMLDivElement;

  $effect(() => {
    const prev = document.activeElement as HTMLElement | null;
    // Enfoca el primer campo, o la ventana si no hay campos.
    const first = panel.querySelector<HTMLElement>('input, select, textarea');
    (first ?? panel).focus({ preventScroll: true });
    return () => prev?.focus?.({ preventScroll: true });
  });

  function keydown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.stopPropagation();
      onclose();
    }
    if (e.key === 'Tab') {
      // El foco no sale de la ventana.
      const f = [...panel.querySelectorAll<HTMLElement>('button, input, select, textarea, [tabindex]:not([tabindex="-1"])')].filter(
        (x) => !x.hasAttribute('disabled') && x.offsetParent !== null,
      );
      if (!f.length) return;
      const i = f.indexOf(document.activeElement as HTMLElement);
      if (e.shiftKey && i <= 0) {
        e.preventDefault();
        f[f.length - 1].focus();
      } else if (!e.shiftKey && i === f.length - 1) {
        e.preventDefault();
        f[0].focus();
      }
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="backdrop"
  onmousedown={(e) => e.target === e.currentTarget && onclose()}
  onkeydown={keydown}
>
  <div
    class="panel"
    class:flush
    style="--w:{width}px"
    role="dialog"
    aria-modal="true"
    aria-label={label}
    tabindex="-1"
    bind:this={panel}
  >
    <button class="close round small" onclick={onclose} aria-label={t('detail.close')}>
      <X size={20} />
    </button>
    {@render children()}
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 50;
    background: rgba(0, 0, 0, 0.72);
    display: flex;
    justify-content: center;
    align-items: flex-start;
    overflow-y: auto;
    padding: 6vh 20px 40px;
    animation: fade 0.18s ease;
  }
  .panel {
    position: relative;
    width: min(var(--w), 100%);
    background: var(--surface);
    border-radius: var(--radius-lg);
    box-shadow: 0 24px 80px rgba(0, 0, 0, 0.65);
    padding: 34px 36px 32px;
    animation: rise 0.24s var(--ease);
    margin-bottom: auto;
  }
  .panel:focus,
  .panel:focus-visible {
    outline: none;
  }
  .panel.flush {
    padding: 0;
    overflow: hidden;
  }
  .close {
    position: absolute;
    top: 14px;
    right: 14px;
    z-index: 3;
    background: #181818;
    border-color: transparent;
  }
  .close:hover {
    background: #2a2a2a;
  }
  @keyframes fade {
    from {
      opacity: 0;
    }
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(14px) scale(0.985);
    }
  }
</style>
