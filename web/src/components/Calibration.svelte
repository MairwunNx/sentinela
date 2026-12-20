<script lang="ts">
  import { api, type Calibration } from "../lib/api";
  import { i18n, t, time } from "../lib/i18n.svelte";
  import { app, failed, isAdmin, notify } from "../lib/state.svelte";

  let { onclose }: { onclose: () => void } = $props();

  let calibration = $state<Calibration | null>(null);
  let minutes = $state(30);
  let busy = $state(false);
  let edits = $state<Record<string, number>>({});

  async function load() {
    try {
      calibration = await api<Calibration>("/api/calibration");
      edits = Object.fromEntries(calibration.cameras.map((camera) => [camera.camera, camera.threshold_db]));
    } catch (error) {
      failed(error);
    }
  }

  $effect(() => {
    void load();
    const timer = setInterval(() => void load(), 15_000);
    return () => clearInterval(timer);
  });

  async function act(action: () => Promise<unknown>) {
    busy = true;
    try {
      await action();
      notify(t("done"));
      await load();
    } catch (error) {
      failed(error);
    } finally {
      busy = false;
    }
  }

  const start = () => act(() => api("/api/calibration", { method: "POST", body: { minutes } }));
  const applySuggested = () => act(() => api("/api/calibration/thresholds", { method: "PUT", body: { apply: "suggested" } }));
  const saveOne = (camera: string, value: number | null) =>
    act(() => api("/api/calibration/thresholds", { method: "PUT", body: { thresholds: { [camera]: value } } }));

  const running = $derived(calibration?.running_until && calibration.running_until > app.now ? calibration.running_until : null);
  const anySuggested = $derived(calibration?.cameras.some((camera) => camera.last?.suggested_db != null) ?? false);
  const round = (value: number | null | undefined) =>
    value == null ? "–" : value.toLocaleString(i18n.language, { minimumFractionDigits: 1, maximumFractionDigits: 1 }).replace("-", "−");
</script>

<div class="backdrop" role="presentation" onclick={onclose}></div>
<div class="dialog" role="dialog" aria-modal="true" aria-label={t("calibration")}>
  <header>
    <h2>{t("calibration")}</h2>
    <button class="plain" onclick={onclose}>{t("close")}</button>
  </header>
  <p class="hint">{t("calibrationHint")}</p>
  {#if running}
    <p class="running">🎧 {t("runningUntil", { time: time(running) })}</p>
  {:else if isAdmin()}
    <div class="start">
      <input type="number" min="1" max="240" bind:value={minutes} aria-label={t("minutes", { n: "" })} />
      <button disabled={busy} onclick={start}>{t("startCalibration", { n: minutes })}</button>
    </div>
  {/if}
  {#if calibration}
    {#each calibration.cameras as camera (camera.camera)}
      <section class="camera">
        <h3>{camera.camera}</h3>
        <dl>
          <dt>{t("background")}</dt>
          <dd>{camera.last?.background_db != null ? t("dbfs", { v: round(camera.last.background_db) }) : "–"}</dd>
          <dt>{t("peak")}</dt>
          <dd>{camera.last?.peak_db != null ? t("dbfs", { v: round(camera.last.peak_db) }) : "–"}</dd>
          <dt>{t("suggested")}</dt>
          <dd>{camera.last?.suggested_db != null ? t("db", { v: round(camera.last.suggested_db) }) : "–"}</dd>
          <dt>{t("threshold")}</dt>
          <dd>{t("db", { v: round(camera.threshold_db) })} <span class="hint">({camera.source === "saved" ? t("saved") : t("fromConfig")})</span></dd>
        </dl>
        {#if !camera.last}
          <p class="hint">{t("noCalibration")}</p>
        {:else if camera.last.error}
          <p class="bad">{camera.last.error}</p>
        {/if}
        {#if isAdmin()}
          <div class="edit">
            <input type="number" min="3" max="60" step="0.5" bind:value={edits[camera.camera]} aria-label={t("threshold")} />
            <button disabled={busy} onclick={() => saveOne(camera.camera, edits[camera.camera])}>{t("save")}</button>
            {#if camera.source === "saved"}
              <button class="plain" disabled={busy} onclick={() => saveOne(camera.camera, null)}>{t("resetToConfig")}</button>
            {/if}
          </div>
        {/if}
      </section>
    {/each}
    {#if isAdmin() && anySuggested}
      <button disabled={busy} onclick={applySuggested}>{t("applySuggested")}</button>
    {/if}
  {:else}
    <p class="hint">{t("loading")}</p>
  {/if}
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgb(0 0 0 / 0.45);
    z-index: 10;
  }
  .dialog {
    position: fixed;
    z-index: 11;
    inset: auto 0 0 0;
    max-height: 90dvh;
    overflow: auto;
    background: var(--bg);
    border-radius: 1rem 1rem 0 0;
    padding: 1rem;
  }
  @media (min-width: 700px) {
    .dialog {
      inset: 5dvh auto auto 50%;
      transform: translateX(-50%);
      width: 36rem;
      border-radius: 1rem;
    }
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  h2 {
    margin: 0;
  }
  .hint {
    color: var(--hint);
    font-size: 0.85rem;
  }
  .bad {
    color: var(--danger);
  }
  .running {
    font-weight: 600;
  }
  .start,
  .edit {
    display: flex;
    gap: 0.5rem;
    align-items: center;
    flex-wrap: wrap;
  }
  input[type="number"] {
    width: 5rem;
  }
  .camera {
    margin: 0.75rem 0;
    padding: 0.75rem;
    border-radius: 0.75rem;
    background: var(--card);
  }
  h3 {
    margin: 0 0 0.4rem;
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 0.2rem 0.75rem;
    margin: 0 0 0.5rem;
  }
  dt {
    color: var(--hint);
  }
  dd {
    margin: 0;
  }
</style>
