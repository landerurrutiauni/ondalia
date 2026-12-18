<!-- Presentación al abrir: el anillo se dibuja y aparece «ondalia». -->
<script lang="ts">
  import Logo from './Logo.svelte';

  let { ondone }: { ondone: () => void } = $props();
  let leaving = $state(false);

  $effect(() => {
    const a = setTimeout(() => (leaving = true), 1700);
    const b = setTimeout(ondone, 2150);
    return () => {
      clearTimeout(a);
      clearTimeout(b);
    };
  });
</script>

<div class="intro" class:leaving aria-hidden="true">
  <Logo size={96} animate />
</div>

<style>
  .intro {
    position: fixed;
    inset: 0;
    z-index: 100;
    display: grid;
    place-items: center;
    background: var(--bg);
    transition:
      opacity 0.45s ease,
      transform 0.45s ease;
  }
  .intro.leaving {
    opacity: 0;
    transform: scale(1.04);
    pointer-events: none;
  }
</style>
