<!-- Icono de una lista: inicial sobre un color propio de cada lista. -->
<script lang="ts">
  let { id, name, size = 32 }: { id: string; name: string; size?: number } = $props();

  const PALETTE = [
    ['#7b2ff0', '#b77cff'],
    ['#1f6feb', '#6fb3ff'],
    ['#0f9d8a', '#5fe0c6'],
    ['#d9822b', '#ffc06b'],
    ['#c2387a', '#ff8fbf'],
    ['#5a6270', '#a3acb9'],
  ];
  const colors = $derived.by(() => {
    let h = 0;
    for (const c of id) h = (h * 31 + c.charCodeAt(0)) >>> 0;
    return PALETTE[h % PALETTE.length];
  });
  const initial = $derived((name.trim()[0] ?? '?').toUpperCase());
</script>

<span
  class="avatar"
  style="--a:{colors[0]};--b:{colors[1]};width:{size}px;height:{size}px;font-size:{size * 0.5}px"
  aria-hidden="true">{initial}</span
>

<style>
  .avatar {
    display: inline-grid;
    place-items: center;
    flex: none;
    border-radius: 5px;
    background: linear-gradient(145deg, var(--b), var(--a) 70%);
    color: #fff;
    font-weight: 800;
    text-shadow: 0 1px 2px rgba(0, 0, 0, 0.25);
  }
</style>
