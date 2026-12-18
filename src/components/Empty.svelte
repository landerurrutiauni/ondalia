<!-- Estado vacío: qué pasa y qué hacer. -->
<script lang="ts">
  import type { Snippet } from 'svelte';
  import Logo from './Logo.svelte';

  let { title, body, children }: { title: string; body?: string; children?: Snippet } = $props();
</script>

<div class="empty">
  <Logo size={64} wordmark={false} />
  <h2>{title}</h2>
  {#if body}<p>{body}</p>{/if}
  {@render children?.()}
</div>

<style>
  .empty {
    display: grid;
    justify-items: center;
    gap: 14px;
    text-align: center;
    padding: calc(var(--nav-h) + 12vh) var(--pad-x) 60px;
    max-width: 640px;
    margin: 0 auto;
  }
  .empty :global(svg) {
    margin-bottom: 8px;
    opacity: 0.85;
  }
  h2 {
    font-size: 1.6rem;
    font-weight: 750;
    letter-spacing: -0.01em;
  }
  p {
    color: var(--text-2);
    font-size: 1.02rem;
    text-wrap: pretty;
  }
</style>
