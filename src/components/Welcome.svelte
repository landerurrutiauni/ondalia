<!-- Primera vez, sin listas: qué es la app y cómo empezar. -->
<script lang="ts">
  import { app } from '../lib/store.svelte';
  import { i18n, t, type LangSetting } from '../lib/i18n.svelte';
  import Logo from './Logo.svelte';

  const langs: [LangSetting, string][] = [
    ['es', 'Español'],
    ['en', 'English'],
  ];
</script>

<div class="welcome">
  <div class="sky" aria-hidden="true">
    <div class="eclipse"><Logo size={560} wordmark={false} /></div>
  </div>
  <header>
    <Logo size={34} />
    <div class="langs" role="radiogroup" aria-label={t('settings.language')}>
      {#each langs as [value, label]}
        <button role="radio" aria-checked={i18n.lang === value} class:on={i18n.lang === value} onclick={() => app.setLang(value)}>{label}</button>
      {/each}
    </div>
  </header>
  <main>
    <h1>{t('welcome.title')}</h1>
    <p class="body">{t('welcome.body')}</p>
    <button class="btn accent cta" onclick={() => (app.form = { editing: null })}>{t('welcome.cta')}</button>
    <p class="note">{t('welcome.note')}</p>
  </main>
</div>

<style>
  .welcome {
    position: relative;
    height: 100%;
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }
  .sky {
    position: absolute;
    inset: 0;
    background:
      radial-gradient(45% 60% at 72% 42%, rgba(111, 38, 220, 0.38), transparent 70%),
      radial-gradient(80% 80% at 10% 110%, rgba(0, 0, 0, 0.7), transparent 60%);
  }
  .eclipse {
    position: absolute;
    right: 6vw;
    top: 50%;
    transform: translateY(-50%);
    opacity: 0.95;
  }
  header {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 24px var(--pad-x);
  }
  .langs {
    display: flex;
    gap: 4px;
  }
  .langs button {
    padding: 6px 12px;
    border-radius: var(--radius);
    color: var(--text-2);
    font-weight: 600;
    font-size: 0.9rem;
  }
  .langs button:hover {
    color: #fff;
  }
  .langs button.on {
    color: #fff;
    background: rgba(255, 255, 255, 0.12);
  }
  main {
    position: relative;
    margin: auto 0;
    padding: 0 var(--pad-x) 8vh;
    max-width: 760px;
  }
  h1 {
    font-size: clamp(2.6rem, 5.4vw, 4.8rem);
    line-height: 1;
    font-weight: 820;
    letter-spacing: -0.04em;
    text-wrap: balance;
  }
  .body {
    margin-top: 22px;
    font-size: clamp(1.05rem, 1.4vw, 1.3rem);
    color: #dcdcdc;
    max-width: 56ch;
    text-wrap: pretty;
  }
  .cta {
    margin-top: 32px;
    height: 54px;
    padding: 0 34px;
    font-size: 1.2rem;
  }
  .note {
    margin-top: 18px;
    font-size: 0.9rem;
    color: var(--text-3);
  }
  @media (max-width: 1100px) {
    .eclipse {
      opacity: 0.35;
    }
  }
</style>
