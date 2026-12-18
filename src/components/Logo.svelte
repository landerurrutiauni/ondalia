<!--
  Marca de Nova IPTV: un eclipse (anillo violeta) con un destello blanco
  arriba a la derecha. En el logotipo hace de «o» en «nova».
-->
<script lang="ts">
  let {
    size = 26,
    wordmark = true,
    animate = false,
  }: { size?: number; wordmark?: boolean; animate?: boolean } = $props();
  const uid = Math.random().toString(36).slice(2, 8);
</script>

{#snippet ring(px: number)}
  <svg
    class="ring"
    class:animate
    width={px}
    height={px}
    viewBox="0 0 100 100"
    aria-hidden="true"
  >
    <defs>
      <linearGradient id="r{uid}" x1="0.15" y1="0.9" x2="0.85" y2="0.1">
        <stop offset="0" stop-color="#6d24e6" />
        <stop offset="0.6" stop-color="#9f45f5" />
        <stop offset="1" stop-color="#d9b8ff" />
      </linearGradient>
      <radialGradient id="f{uid}">
        <stop offset="0" stop-color="#fff" />
        <stop offset="0.25" stop-color="#fff" stop-opacity="0.95" />
        <stop offset="0.55" stop-color="#e4cfff" stop-opacity="0.45" />
        <stop offset="1" stop-color="#b07cff" stop-opacity="0" />
      </radialGradient>
      <filter id="g{uid}" x="-30%" y="-30%" width="160%" height="160%">
        <feGaussianBlur stdDeviation="4" />
      </filter>
    </defs>
    <circle class="glow" cx="50" cy="50" r="33" fill="none" stroke="#8b3cf0" stroke-width="10" opacity="0.55" filter="url(#g{uid})" />
    <circle class="stroke" cx="50" cy="50" r="33" fill="none" stroke="url(#r{uid})" stroke-width="9" pathLength="100" />
    <g class="flare">
      <circle cx="73.3" cy="26.7" r="17" fill="url(#f{uid})" />
      <ellipse cx="73.3" cy="26.7" rx="20" ry="1.6" fill="#fff" opacity="0.7" />
    </g>
  </svg>
{/snippet}

{#if wordmark}
  <span class="wordmark" style="font-size:{size}px" class:animate aria-label="Nova IPTV" role="img">
    <span class="l" aria-hidden="true">n</span>{@render ring(size * 0.74)}<span class="l" aria-hidden="true">va</span>
  </span>
{:else}
  {@render ring(size)}
{/if}

<style>
  .wordmark {
    display: inline-flex;
    align-items: baseline;
    font-weight: 800;
    letter-spacing: -0.045em;
    line-height: 1;
    color: #fff;
  }
  .wordmark .ring {
    margin: 0 0.02em 0 0.04em;
    transform: translateY(0.07em);
    align-self: baseline;
  }
  .ring {
    overflow: visible;
    flex: none;
  }

  /* Intro: el anillo se dibuja, luego aparece el destello. */
  .ring.animate .stroke {
    stroke-dasharray: 100;
    stroke-dashoffset: 100;
    animation: draw 0.9s var(--ease) 0.1s forwards;
  }
  .ring.animate .glow {
    opacity: 0;
    animation: fade-in 0.8s ease 0.5s forwards;
  }
  .ring.animate .flare {
    transform-origin: 73.3px 26.7px;
    transform: scale(0);
    animation: bloom 0.7s var(--ease) 0.85s forwards;
  }
  .wordmark.animate .l {
    opacity: 0;
    animation: fade-in 0.6s ease 0.95s forwards;
  }
  @keyframes draw {
    to {
      stroke-dashoffset: 0;
    }
  }
  @keyframes fade-in {
    to {
      opacity: 1;
    }
  }
  .ring.animate .glow {
    animation-name: glow-in;
  }
  @keyframes glow-in {
    to {
      opacity: 0.55;
    }
  }
  @keyframes bloom {
    0% {
      transform: scale(0);
    }
    60% {
      transform: scale(1.35);
    }
    100% {
      transform: scale(1);
    }
  }
</style>
