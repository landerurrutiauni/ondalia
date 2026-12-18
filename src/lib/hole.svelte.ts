// Dónde está el hueco del vídeo, en píxeles CSS, para que la página pinte su
// propio fondo alrededor (ver `Backdrop` en App.svelte).
export interface HoleRect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export const hole = $state<{ rect: HoleRect | null }>({ rect: null });
