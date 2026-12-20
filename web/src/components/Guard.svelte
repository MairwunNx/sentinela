<script lang="ts">
  import { api, ApiError, type Mode } from "../lib/api";
  import { t, time } from "../lib/i18n.svelte";
  import { app, failed, isAdmin, notify, reason, refreshMode } from "../lib/state.svelte";

  let busy = $state(false);
  let confirm = $state<string | null>(null);

  const mode = $derived(app.mode);
  const guarded = $derived(mode !== null && mode.mode !== "DISARMED");
  const left = $derived(mode?.deadline ? Math.max(0, Math.ceil((mode.deadline - app.now) / 1000)) : null);
  const paused = $derived(mode?.pause_until && mode.pause_until > app.now ? mode.pause_until : null);

  async function run(action: () => Promise<unknown>) {
    busy = true;
    try {
      await action();
      await refreshMode();
    } catch (error) {
      failed(error);
    } finally {
      busy = false;
    }
  }

  async function arm(confirmed = false) {
    // The service refuses to arm with a camera out of reach until the person confirms: ask first.
    const offline = app.status?.cameras.filter((camera) => camera.rtsp_up === false).map((camera) => camera.name) ?? [];
    if (!confirmed && offline.length > 0) {
      confirm = t("armWithout", { names: offline.join(", ") });
      return;
    }
    busy = true;
    confirm = null;
    try {
      await api<Mode>(`/api/mode/arm${confirmed ? "?confirm=true" : ""}`, { method: "POST" });
      await refreshMode();
    } catch (error) {
      // A camera out of reach: the service arms only once the person confirms.
      if (error instanceof ApiError && error.status === 409 && !confirmed && app.mode?.mode === "DISARMED") confirm = reason(error);
      else failed(error);
    } finally {
      busy = false;
    }
  }

  const disarm = () => run(() => api("/api/mode/disarm", { method: "POST" }));
  const pause = (minutes: number) =>
    run(async () => {
      await api("/api/mode/pause", { method: "POST", body: { minutes } });
      if (minutes > 0) notify(t("pausedUntil", { time: time(Date.now() + minutes * 60_000) }));
    });

  function countdown(seconds: number): string {
    const m = Math.floor(seconds / 60);
    const s = seconds % 60;
    return `${m}:${String(s).padStart(2, "0")}`;
  }
</script>

<section class="guard" data-mode={mode?.mode ?? "LOADING"}>
  {#if mode}
    <p class="state">
      {t(`mode_${mode.mode}`)}
      {#if left !== null && (mode.mode === "ARMING" || mode.mode === "ENTRY_DELAY")}
        <strong class="timer">{countdown(left)}</strong>
      {/if}
    </p>
    {#if mode.trigger && (mode.mode === "ALARM" || mode.mode === "ENTRY_DELAY")}
      <p class="trigger">{t("trigger", { trigger: mode.trigger })}</p>
    {/if}
    <div class="switch" role="group">
      <button class={{ on: !guarded }} disabled={busy || !isAdmin() || !guarded} onclick={disarm}>
        🏠 {mode.mode === "ARMING" ? t("cancel") : t("home")}
      </button>
      <button class={{ on: guarded }} disabled={busy || !isAdmin() || guarded} onclick={() => arm()}>
        🛡️ {t("guarded")}
      </button>
    </div>
    {#if confirm}
      <div class="confirm">
        <p>{confirm}</p>
        <button disabled={busy} onclick={() => arm(true)}>{t("confirmArm")}</button>
        <button class="plain" onclick={() => (confirm = null)}>{t("cancel")}</button>
      </div>
    {/if}
    {#if isAdmin()}
      <div class="pause">
        {#if paused}
          <span>🔕 {t("pausedUntil", { time: time(paused) })}</span>
          <button class="plain" disabled={busy} onclick={() => pause(0)}>{t("unpause")}</button>
        {:else}
          <span>🔕 {t("pause")}:</span>
          {#each [15, 60] as minutes (minutes)}
            <button class="plain" disabled={busy} onclick={() => pause(minutes)}>{t("minutes", { n: minutes })}</button>
          {/each}
        {/if}
      </div>
    {:else}
      <p class="hint">{t("viewer")}</p>
    {/if}
  {:else}
    <p class="state">{t("loading")}</p>
  {/if}
</section>

<style>
  .guard {
    padding: 1rem;
    border-radius: 1rem;
    background: var(--card);
    border: 2px solid transparent;
  }
  .guard[data-mode="ARMED"] {
    border-color: var(--ok);
  }
  .guard[data-mode="ARMING"],
  .guard[data-mode="ENTRY_DELAY"] {
    border-color: var(--warn);
  }
  .guard[data-mode="ALARM"] {
    border-color: var(--danger);
    background: color-mix(in srgb, var(--danger) 18%, var(--card));
  }
  .state {
    margin: 0 0 0.75rem;
    font-size: 1.25rem;
    font-weight: 600;
    display: flex;
    gap: 0.5rem;
    align-items: baseline;
    flex-wrap: wrap;
  }
  .timer {
    font-variant-numeric: tabular-nums;
    font-size: 1.6rem;
  }
  .trigger {
    margin: -0.25rem 0 0.75rem;
    color: var(--hint);
  }
  .hint {
    margin: 0.75rem 0 0;
    color: var(--hint);
  }
  .switch {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.5rem;
  }
  .switch button {
    min-height: 3.5rem;
    font-size: 1.05rem;
    font-weight: 600;
    border-radius: 0.75rem;
    background: var(--secondary);
    color: var(--text);
  }
  .switch button.on {
    background: var(--accent);
    color: var(--accent-text);
  }
  .switch button:disabled:not(.on) {
    opacity: 0.6;
  }
  .switch button.on:disabled {
    opacity: 1;
  }
  .confirm {
    margin-top: 0.75rem;
    padding: 0.75rem;
    border-radius: 0.75rem;
    background: color-mix(in srgb, var(--warn) 20%, var(--card));
  }
  .confirm p {
    margin: 0 0 0.5rem;
  }
  .pause {
    margin-top: 0.75rem;
    display: flex;
    gap: 0.5rem;
    align-items: center;
    flex-wrap: wrap;
    color: var(--hint);
  }
</style>
