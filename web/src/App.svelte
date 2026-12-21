<script lang="ts">
  import { api, useCsrf, type Camera, type Language, type Me } from "./lib/api";
  import { i18n, languages, t } from "./lib/i18n.svelte";
  import { app, failed, refreshMode, refreshStatus } from "./lib/state.svelte";
  import { startTelegram } from "./lib/telegram";
  import Archive from "./components/Archive.svelte";
  import Calibration from "./components/Calibration.svelte";
  import CameraView from "./components/CameraView.svelte";
  import Guard from "./components/Guard.svelte";
  import Incidents from "./components/Incidents.svelte";
  import Indicators from "./components/Indicators.svelte";
  import Triggers from "./components/Triggers.svelte";

  const inTelegram = startTelegram();
  let calibrating = $state(false);
  let ready = $state(false);

  $effect(() => {
    void start();
    const clock = setInterval(() => (app.now = Date.now()), 500);
    // The mode changes from the bot or a sensor too: the page asks every few seconds.
    const mode = setInterval(() => refreshMode().catch(() => {}), 3000);
    const status = setInterval(() => refreshStatus().catch(() => {}), 10_000);
    return () => {
      clearInterval(clock);
      clearInterval(mode);
      clearInterval(status);
    };
  });

  $effect(() => {
    document.documentElement.lang = i18n.language;
  });

  async function start() {
    try {
      const me = await api<Me>("/api/me");
      useCsrf(me.csrf);
      i18n.language = me.language;
      app.me = me;
      ready = true;
      const [cameras] = await Promise.all([api<Camera[]>("/api/cameras"), refreshMode(), refreshStatus()]);
      app.cameras = cameras.filter((camera) => camera.enabled);
    } catch (error) {
      failed(error);
    }
  }

  async function choose(language: Language) {
    const before = i18n.language;
    i18n.language = language;
    try {
      await api("/api/me/language", { method: "PUT", body: { language } });
    } catch (error) {
      i18n.language = before;
      failed(error);
    }
  }

  async function signOut() {
    try {
      await api("/api/auth/sign-out", { method: "POST" });
    } finally {
      location.reload();
    }
  }
</script>

<header class="top">
  <h1>🛡️ {t("title")}</h1>
  <div class="tools">
    <select aria-label={t("language")} value={i18n.language} onchange={(event) => choose(event.currentTarget.value as Language)}>
      {#each languages as language (language.code)}
        <option value={language.code}>{language.name}</option>
      {/each}
    </select>
    {#if ready && !inTelegram}
      <button class="plain" onclick={signOut}>{t("signOut")}</button>
    {/if}
  </div>
</header>

<main>
  <div class="first">
    <Guard />
    <Indicators />
  </div>

  <section class="cameras" aria-label={t("cameras")}>
    {#each app.cameras as camera (camera.name)}
      <CameraView {camera} />
    {/each}
  </section>

  <Archive />

  <div class="more">
    <Triggers />
    <section class="card">
      <h2>{t("calibration")}</h2>
      <p class="hint">{t("calibrationHint")}</p>
      <button onclick={() => (calibrating = true)}>🎧 {t("calibrate")}</button>
    </section>
  </div>

  <Incidents />
</main>

{#if calibrating}
  <Calibration onclose={() => (calibrating = false)} />
{/if}

{#if app.notice}
  <div class={["notice", { error: app.notice.error }]} role="status">{app.notice.text}</div>
{/if}

<style>
  .top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    padding: 0.6rem 0.9rem;
    max-width: 80rem;
    margin: 0 auto;
  }
  h1 {
    font-size: 1.15rem;
    margin: 0;
  }
  .tools {
    display: flex;
    gap: 0.4rem;
    align-items: center;
  }
  main {
    max-width: 80rem;
    margin: 0 auto;
    padding: 0 0.75rem 2rem;
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }
  .first {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }
  .cameras {
    display: grid;
    grid-template-columns: 1fr;
    gap: 0.75rem;
  }
  .more {
    display: grid;
    grid-template-columns: 1fr;
    gap: 0.75rem;
  }
  .hint {
    color: var(--hint);
    font-size: 0.85rem;
    margin-top: 0;
  }
  .notice {
    position: fixed;
    left: 50%;
    bottom: 1rem;
    transform: translateX(-50%);
    max-width: calc(100% - 2rem);
    padding: 0.6rem 1rem;
    border-radius: 0.75rem;
    background: var(--text);
    color: var(--bg);
    z-index: 20;
  }
  .notice.error {
    background: var(--danger);
    color: #fff;
  }
  @media (min-width: 900px) {
    .first {
      display: grid;
      grid-template-columns: 1fr 1fr;
      align-items: start;
    }
    .cameras,
    .more {
      grid-template-columns: 1fr 1fr;
    }
  }
</style>
