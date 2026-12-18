import '@fontsource-variable/figtree';
import './app.css';
import { mount } from 'svelte';
import App from './App.svelte';

// Sin menú contextual del navegador: esto es una aplicación, no una web.
window.addEventListener('contextmenu', (e) => {
  const el = e.target as HTMLElement | null;
  if (!el?.closest('input, textarea')) e.preventDefault();
});

export default mount(App, { target: document.getElementById('app')! });
