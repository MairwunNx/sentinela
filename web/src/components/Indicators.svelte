<script lang="ts">
  import { bytes, t, time } from "../lib/i18n.svelte";
  import { app } from "../lib/state.svelte";

  const status = $derived(app.status);
  const storage = $derived(status?.storage);
  const share = $derived(storage?.stored_bytes != null && storage.budget_bytes > 0 ? storage.stored_bytes / storage.budget_bytes : null);
  const online = $derived(status?.cameras.filter((camera) => camera.rtsp_up && camera.lost_since === null).length ?? 0);
</script>

<section class="indicators" aria-label={t("indicators")}>
  {#if status?.home_lost_since}
    <p class="alarm">⚠️ {t("homeLost", { time: time(status.home_lost_since) })}</p>
  {/if}
  <div class="row">
    <div class="tile">
      <span class="label">{t("cameras")}</span>
      <strong class={{ bad: status !== null && online < (status?.cameras.length ?? 0) }}>
        {status ? `${online} / ${status.cameras.length}` : "…"}
      </strong>
    </div>
    <div class="tile">
      <span class="label">{t("tunnel")}</span>
      {#if !status}
        <strong>…</strong>
      {:else if !status.router}
        <strong class="dim">{t("tunnelNone")}</strong>
      {:else if status.router.round_trip_ms !== null}
        <strong>{t("ms", { v: Math.round(status.router.round_trip_ms) })}</strong>
      {:else if status.router.up === null}
        <strong class="dim">{t("unknown")}</strong>
      {:else}
        <strong class="bad">{t("tunnelDown")}</strong>
      {/if}
    </div>
    <div class="tile wide">
      <span class="label">{t("storage")}</span>
      {#if storage && storage.stored_bytes !== null && share !== null}
        <strong class={{ bad: share > 0.9 }}>{t("storageOf", { used: bytes(storage.stored_bytes), budget: bytes(storage.budget_bytes) })}</strong>
        <span class="bar" style:--share={Math.min(1, share)}></span>
        {#if storage.queued_bytes}
          <span class="label">{t("queue", { queued: bytes(storage.queued_bytes) })}</span>
        {/if}
        {#if storage.bucket_up === false}
          <span class="label bad">{t("bucketDown")}</span>
        {/if}
      {:else}
        <strong class="dim">{t("storageUnknown")}</strong>
      {/if}
    </div>
  </div>
</section>

<style>
  .alarm {
    margin: 0 0 0.5rem;
    padding: 0.6rem 0.8rem;
    border-radius: 0.75rem;
    background: color-mix(in srgb, var(--danger) 25%, var(--card));
    font-weight: 600;
  }
  .row {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.5rem;
  }
  .tile {
    background: var(--card);
    border-radius: 0.75rem;
    padding: 0.6rem 0.8rem;
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
    min-width: 0;
  }
  .tile.wide {
    grid-column: 1 / -1;
  }
  .label {
    color: var(--hint);
    font-size: 0.8rem;
  }
  .bad {
    color: var(--danger);
  }
  .dim {
    color: var(--hint);
    font-weight: 500;
  }
  .bar {
    display: block;
    height: 0.4rem;
    border-radius: 0.2rem;
    background: linear-gradient(to right, var(--accent) calc(var(--share) * 100%), var(--secondary) 0);
  }
  @media (min-width: 900px) {
    .row {
      grid-template-columns: 1fr 1fr 2fr;
    }
    .tile.wide {
      grid-column: auto;
    }
  }
</style>
