<!-- Cargando: el anillo de la marca girando. -->
<script lang="ts">
  let { size = 64 }: { size?: number } = $props();
</script>

<svg class="spinner" width={size} height={size} viewBox="0 0 50 50" role="presentation">
  <defs>
    <linearGradient id="spin-grad" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#fff" />
      <stop offset="0.5" stop-color="#c08cff" />
      <stop offset="1" stop-color="#9f45f5" stop-opacity="0" />
    </linearGradient>
  </defs>
  <circle cx="25" cy="25" r="20" fill="none" stroke="rgba(255,255,255,0.12)" stroke-width="3.5" />
  <circle class="arc" cx="25" cy="25" r="20" fill="none" stroke="url(#spin-grad)" stroke-width="3.5" stroke-linecap="round" stroke-dasharray="46 80" />
  <circle class="dot" cx="25" cy="5" r="2.6" fill="#fff" />
</svg>

<style>
  .spinner {
    animation: spin 0.95s linear infinite;
    filter: drop-shadow(0 0 8px rgba(159, 69, 245, 0.55));
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
