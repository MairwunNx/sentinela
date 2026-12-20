<script lang="ts">
  import { api, type Camera } from "../lib/api";
  import { t, time } from "../lib/i18n.svelte";
  import { canPlayLive, playLive, type LiveState } from "../lib/live";
  import { app, failed, isAdmin } from "../lib/state.svelte";

  let { camera }: { camera: Camera } = $props();

  let video: HTMLVideoElement | undefined = $state();
  let live = $state<LiveState>("connecting");
  let liveError = $state("");
  let muted = $state(true);
  let hd = $state(false);
  let attempt = $state(0);
  let visible = $state(document.visibilityState === "visible");

  const link = $derived(app.status?.cameras.find((one) => one.name === camera.name) ?? null);
  const online = $derived(link === null || link.rtsp_up === null ? null : link.rtsp_up && link.lost_since === null);
  const sub = $derived(camera.has_substream && !hd);

  // The stream runs while the page is in sight: a hidden tab frees go2rtc's session with the camera.
  $effect(() => {
    const onVisibility = () => (visible = document.visibilityState === "visible");
    document.addEventListener("visibilitychange", onVisibility);
    return () => document.removeEventListener("visibilitychange", onVisibility);
  });

  $effect(() => {
    void attempt;
    if (!video || !visible || !canPlayLive()) {
      if (!canPlayLive()) {
        live = "failed";
        liveError = t("noMse");
      }
      return;
    }
    const url = `/api/cameras/${encodeURIComponent(camera.name)}/live${sub ? "?sub=true" : ""}`;
    return playLive(video, url, (state, why) => {
      live = state;
      liveError = why ?? "";
    });
  });

  $effect(() => {
    if (video) video.muted = muted;
  });

  // Turning: a move lasts 1.5 s unless repeated, so the arrow repeats it every half second while held and stops at
  // the release. A lost connection stops the camera by itself.
  type Direction = "left" | "right" | "up" | "down";
  let held: Direction | null = null;
  let repeat: ReturnType<typeof setInterval> | undefined;
  // One request at a time, in order: a stop never overtakes the move before it.
  let queue: Promise<unknown> = Promise.resolve();
  let moving = false;

  function turn(how: "move" | "stop", direction?: Direction): Promise<unknown> {
    const path = `/api/cameras/${encodeURIComponent(camera.name)}/turn/${how}`;
    queue = queue.then(() => api(path, { method: "POST", body: direction ? { direction } : undefined }));
    return queue;
  }

  function move(direction: Direction, report: boolean) {
    // A repeat waits for the previous move to answer instead of piling up on a slow link.
    if (moving) return;
    moving = true;
    turn("move", direction)
      .catch((error) => {
        queue = Promise.resolve();
        if (report) failed(error);
      })
      .finally(() => (moving = false));
  }

  function press(event: PointerEvent, direction: Direction) {
    event.preventDefault();
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    if (held) return;
    held = direction;
    move(direction, true);
    repeat = setInterval(() => move(direction, false), 500);
  }

  function release() {
    if (!held) return;
    held = null;
    clearInterval(repeat);
    turn("stop").catch((error) => {
      queue = Promise.resolve();
      failed(error);
    });
  }

  const arrows: { direction: Direction; symbol: string; key: "left" | "right" | "up" | "down" }[] = [
    { direction: "up", symbol: "▲", key: "up" },
    { direction: "left", symbol: "◀", key: "left" },
    { direction: "right", symbol: "▶", key: "right" },
    { direction: "down", symbol: "▼", key: "down" },
  ];
</script>

<article class="camera">
  <header>
    <span class={["dot", { ok: online === true, bad: online === false }]}></span>
    <strong>{camera.name}</strong>
    <span class="meta">
      {#if online === null}
        {t("unknown")}
      {:else if online}
        {t("online")}{#if link?.frame_age_s != null}, {t("frameAge", { s: Math.round(link.frame_age_s) })}{/if}
      {:else}
        {t("offline")}{#if link?.lost_since}, {t("lostSince", { time: time(link.lost_since) })}{/if}
      {/if}
    </span>
  </header>
  <div class="screen">
    <!-- svelte-ignore a11y_media_has_caption -->
    <video bind:this={video} autoplay playsinline muted></video>
    {#if live !== "playing"}
      <div class="overlay">
        {#if live === "connecting"}
          {t("connecting")}
        {:else}
          <span>{t("liveFailed", { reason: liveError })}</span>
          <button class="plain" onclick={() => (attempt += 1)}>{t("retry")}</button>
        {/if}
      </div>
    {/if}
    {#if camera.ptz && isAdmin()}
      <div class="arrows">
        {#each arrows as arrow (arrow.direction)}
          <button
            class="arrow {arrow.direction}"
            aria-label={t(arrow.key)}
            title={t(arrow.key)}
            onpointerdown={(event) => press(event, arrow.direction)}
            onpointerup={release}
            onpointercancel={release}
            onlostpointercapture={release}
            oncontextmenu={(event) => event.preventDefault()}>{arrow.symbol}</button
          >
        {/each}
      </div>
    {/if}
    <div class="controls">
      <button class="chip" aria-pressed={!muted} title={muted ? t("soundOff") : t("soundOn")} onclick={() => (muted = !muted)}>
        {muted ? "🔇" : "🔊"} {t("sound")}
      </button>
      {#if camera.has_substream}
        <button class="chip" aria-pressed={hd} onclick={() => (hd = !hd)}>{hd ? t("hd") : t("sd")}</button>
      {/if}
    </div>
  </div>
</article>

<style>
  .camera {
    background: var(--card);
    border-radius: 1rem;
    overflow: hidden;
  }
  header {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.6rem 0.8rem;
    flex-wrap: wrap;
  }
  .meta {
    color: var(--hint);
    font-size: 0.85rem;
  }
  .dot {
    width: 0.65rem;
    height: 0.65rem;
    border-radius: 50%;
    background: var(--hint);
  }
  .dot.ok {
    background: var(--ok);
  }
  .dot.bad {
    background: var(--danger);
  }
  .screen {
    position: relative;
    aspect-ratio: 16 / 9;
    background: #000;
  }
  video {
    width: 100%;
    height: 100%;
    object-fit: contain;
    display: block;
  }
  .overlay {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    align-items: center;
    justify-content: center;
    color: #fff;
    text-align: center;
    padding: 1rem;
    font-size: 0.9rem;
  }
  .arrows {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }
  .arrow {
    pointer-events: auto;
    position: absolute;
    width: 2.75rem;
    height: 2.75rem;
    border-radius: 50%;
    background: rgb(0 0 0 / 0.35);
    color: #fff;
    font-size: 1.1rem;
    touch-action: none;
    user-select: none;
    -webkit-user-select: none;
    -webkit-touch-callout: none;
  }
  .arrow:active {
    background: rgb(0 0 0 / 0.6);
  }
  .arrow.up {
    top: 0.4rem;
    left: calc(50% - 1.375rem);
  }
  .arrow.down {
    bottom: 0.4rem;
    left: calc(50% - 1.375rem);
  }
  .arrow.left {
    left: 0.4rem;
    top: calc(50% - 1.375rem);
  }
  .arrow.right {
    right: 0.4rem;
    top: calc(50% - 1.375rem);
  }
  .controls {
    position: absolute;
    left: 0.4rem;
    bottom: 0.4rem;
    display: flex;
    gap: 0.35rem;
  }
  .chip {
    padding: 0.35rem 0.6rem;
    border-radius: 1rem;
    background: rgb(0 0 0 / 0.5);
    color: #fff;
    font-size: 0.8rem;
  }
</style>
