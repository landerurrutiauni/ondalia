<!-- Flecha circular con «10»: atrás o adelante 10 segundos. -->
<script lang="ts">
  let { forward = false, size = 30 }: { forward?: boolean; size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 32 32" aria-hidden="true" class:forward>
  <path d="M16 5.5a10.5 10.5 0 1 1-10.1 7.6" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" />
  <path d="M10.6 2.4 15.6 5.6 11.4 9.8" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round" />
  <text x="16" y="20.4" text-anchor="middle" font-size="9.4" font-weight="800" fill="currentColor" font-family="Figtree Variable, sans-serif">10</text>
</svg>

<style>
  svg {
    display: block;
  }
  /* Adelante: la misma flecha reflejada, con el número sin reflejar. */
  .forward path {
    transform: scaleX(-1);
    transform-origin: 16px 16px;
  }
</style>
