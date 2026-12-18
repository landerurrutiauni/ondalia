<!-- Avisos breves abajo en el centro. -->
<script lang="ts">
  import { app } from '../lib/store.svelte';
</script>

<div class="toasts" aria-live="polite">
  {#each app.toasts as toast (toast.id)}
    <div class="toast">{toast.text}</div>
  {/each}
</div>

<style>
  .toasts {
    position: fixed;
    left: 50%;
    bottom: 34px;
    transform: translateX(-50%);
    z-index: 90;
    display: grid;
    gap: 8px;
    justify-items: center;
    pointer-events: none;
  }
  .toast {
    max-width: min(620px, 90vw);
    padding: 11px 20px;
    border-radius: var(--radius);
    background: rgba(240, 240, 240, 0.96);
    color: #111;
    font-weight: 600;
    font-size: 0.95rem;
    box-shadow: 0 10px 30px rgba(0, 0, 0, 0.5);
    animation: in 0.22s var(--ease);
  }
  @keyframes in {
    from {
      opacity: 0;
      transform: translateY(10px);
    }
  }
</style>
