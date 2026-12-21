<script lang="ts">
  import { api, type Incident } from "../lib/api";
  import { playArchive, type Player } from "../lib/archive";
  import { i18n, t } from "../lib/i18n.svelte";
  import { app, failed } from "../lib/state.svelte";

  type Recording = { camera: string; stream: "main" | "sub"; from: number; to: number; pinned: boolean };

  const DAY_MS = 86_400_000;
  const CLIP_MS = 5 * 60_000;

  let camera = $state("");
  let stream = $state<"sub" | "main">("sub");
  let day = $state(midnight(Date.now()));
  let recordings = $state<Recording[]>([]);
  let incidents = $state<Incident[]>([]);
  let loaded = $state(false);
  let video: HTMLVideoElement | undefined = $state();
  let player: Player | null = null;
  let playing = $state(false);
  let at = $state<number | null>(null);
  let problem = $state("");
  /** The part of the day the line shows: the whole day, or an hour or ten minutes of it to aim closer. */
  let span = $state(DAY_MS);
  let start = $state(midnight(Date.now()));

  const chosen = $derived(camera || app.cameras[0]?.name || "");
  const shown = $derived(recordings.filter((one) => one.camera === chosen && one.stream === stream));
  const marks = $derived(incidents.filter((one) => one.opened_at >= day && one.opened_at < day + DAY_MS && one.cameras.includes(chosen)));
  const today = $derived(midnight(app.now) === day);
  const ticks = $derived([0, 0.25, 0.5, 0.75, 1].map((part) => start + part * span));

  function midnight(ms: number): number {
    const date = new Date(ms);
    date.setHours(0, 0, 0, 0);
    return date.getTime();
  }

  /** The value of the date field: the day in local time. */
  function dayValue(ms: number): string {
    const date = new Date(ms);
    const pad = (n: number) => String(n).padStart(2, "0");
    return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
  }

  function clock(ms: number): string {
    return new Intl.DateTimeFormat(i18n.language, { hour: "2-digit", minute: "2-digit", second: "2-digit" }).format(ms);
  }

  async function load() {
    if (!chosen) return;
    try {
      const to = Math.min(day + DAY_MS, Date.now());
      const [found, latest] = await Promise.all([
        api<Recording[]>(`/api/recordings?camera=${encodeURIComponent(chosen)}&from=${day}&to=${Math.max(to, day + 1)}`),
        api<Incident[]>("/api/incidents?limit=100"),
      ]);
      recordings = found;
      incidents = latest;
      loaded = true;
    } catch (error) {
      failed(error);
    }
  }

  $effect(() => {
    void chosen;
    void day;
    void load();
  });

  $effect(() => {
    if (new URLSearchParams(location.search).get("view") === "archive") {
      document.getElementById("archive")?.scrollIntoView({ behavior: "smooth" });
    }
  });

  // The clock under the picture follows the recording.
  $effect(() => {
    if (!playing) return;
    const timer = setInterval(() => (at = player?.at() ?? at), 500);
    return () => clearInterval(timer);
  });

  $effect(() => () => player?.stop());

  /** Plays from `moment`, or from the next recording after it when nothing was recorded then. */
  async function play(moment: number) {
    const next = shown.find((one) => one.to > moment);
    if (!next || !video) {
      problem = t("archiveNothing");
      return;
    }
    const from = Math.round(Math.max(moment, next.from));
    if (playing && player?.seek(from)) {
      at = from;
      return;
    }
    player?.stop();
    problem = "";
    at = from;
    playing = true;
    player = await playArchive(video, chosen, stream, from, (why) => (problem = t("archiveFailed", { reason: why })));
  }

  function stop() {
    player?.stop();
    player = null;
    playing = false;
    at = null;
  }

  function onLine(event: MouseEvent) {
    const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
    const moment = start + ((event.clientX - box.left) / box.width) * span;
    if (moment <= Date.now()) void play(moment);
  }

  function step(ms: number) {
    if (at !== null) void play(at + ms);
  }

  function pickDay(value: string) {
    const [year, month, date] = value.split("-").map(Number);
    if (!year || !month || !date) return;
    stop();
    day = new Date(year, month - 1, date).getTime();
    span = DAY_MS;
    start = day;
  }

  /** Shows `next` of the day around what plays, or around the latest recording. */
  function zoom(next: number) {
    const centre = at ?? shown.at(-1)?.to ?? day + DAY_MS / 2;
    span = next;
    start = within(centre - next / 2);
  }

  function shift(direction: number) {
    start = within(start + (direction * span) / 2);
  }

  function within(moment: number): number {
    return Math.max(day, Math.min(day + DAY_MS - span, moment));
  }

  function tick(ms: number): string {
    return new Intl.DateTimeFormat(i18n.language, { hour: "2-digit", minute: "2-digit" }).format(ms);
  }

  function pickCamera(name: string) {
    stop();
    camera = name;
  }

  function pickStream(next: "sub" | "main") {
    const moment = at;
    stop();
    stream = next;
    if (moment !== null) void play(moment);
  }

  const left = (ms: number) => `${Math.max(0, Math.min(100, ((ms - start) / span) * 100))}%`;
  const width = (from: number, to: number) => `max(2px, ${((Math.min(to, start + span) - Math.max(from, start)) / span) * 100}%)`;
  const visible = (from: number, to: number) => to > start && from < start + span;
</script>

<section class="card" id="archive">
  <h2>🗂 {t("archive")}</h2>
  <div class="row">
    {#each app.cameras as one (one.name)}
      <button class={["chip", { on: one.name === chosen }]} onclick={() => pickCamera(one.name)}>{one.name}</button>
    {/each}
    <button class={["chip", { on: stream === "main" }]} title={t("archiveHd")} onclick={() => pickStream(stream === "sub" ? "main" : "sub")}>
      {stream === "main" ? t("hd") : t("sd")}
    </button>
    <input type="date" aria-label={t("archiveDay")} value={dayValue(day)} max={dayValue(Date.now())} onchange={(event) => pickDay(event.currentTarget.value)} />
  </div>

  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <div class="line" role="slider" tabindex="0" aria-label={t("archiveLine")} aria-valuenow={at ?? day} aria-valuemin={start} aria-valuemax={start + span} onclick={onLine}>
    {#each shown.filter((one) => visible(one.from, one.to)) as one (one.from)}
      <span class={["piece", { pinned: one.pinned }]} style:left={left(one.from)} style:width={width(one.from, one.to)}></span>
    {/each}
    {#each marks.filter((one) => visible(one.opened_at, one.opened_at)) as mark (mark.id)}
      <span class="mark" style:left={left(mark.opened_at)} title={mark.summary ?? ""}></span>
    {/each}
    {#if today && app.now < start + span}
      <span class="future" style:left={left(app.now)}></span>
    {/if}
    {#if at !== null && visible(at, at)}
      <span class="cursor" style:left={left(at)}></span>
    {/if}
  </div>
  <div class="hours">
    {#each ticks as moment, index (index)}<span>{span === DAY_MS ? String(index * 6).padStart(2, "0") : tick(moment)}</span>{/each}
  </div>
  <div class="row">
    {#each [DAY_MS, 3_600_000, 600_000] as option (option)}
      <button class={["chip", { on: span === option }]} onclick={() => zoom(option)}>{t(option === DAY_MS ? "zoomDay" : option === 3_600_000 ? "zoomHour" : "zoomTen")}</button>
    {/each}
    {#if span < DAY_MS}
      <button class="plain" aria-label={t("earlier")} onclick={() => shift(-1)}>‹</button>
      <button class="plain" aria-label={t("later")} onclick={() => shift(1)}>›</button>
    {/if}
  </div>

  {#if loaded && shown.length === 0}
    <p class="hint">{t("archiveEmpty")}</p>
  {:else}
    <p class="hint">{t("archiveHint")}</p>
  {/if}

  <div class={["screen", { hidden: !playing }]}>
    <!-- svelte-ignore a11y_media_has_caption -->
    <video bind:this={video} controls playsinline></video>
  </div>
  {#if problem}<p class="hint error">{problem}</p>{/if}
  {#if playing}
    <div class="row">
      <strong>{at !== null ? clock(at) : "…"}</strong>
      <button class="plain" onclick={() => step(-60_000)}>{t("minuteBack")}</button>
      <button class="plain" onclick={() => step(60_000)}>{t("minuteForward")}</button>
      {#if at !== null}
        <a class="plain" href={`/api/cameras/${encodeURIComponent(chosen)}/clip?from=${Math.round(at)}&to=${Math.round(at) + CLIP_MS}`} download>{t("downloadMinutes")}</a>
      {/if}
      <button class="plain" onclick={stop}>{t("closeClip")}</button>
    </div>
  {/if}
</section>

<style>
  .row {
    display: flex;
    gap: 0.4rem;
    flex-wrap: wrap;
    align-items: center;
    margin: 0.4rem 0;
  }
  .chip {
    padding: 0.35rem 0.7rem;
    border-radius: 1rem;
    background: var(--secondary);
    color: var(--text);
    font-size: 0.85rem;
  }
  .chip.on {
    background: var(--accent);
    color: var(--accent-text);
  }
  input[type="date"] {
    background: var(--secondary);
    color: var(--text);
    border: 0;
    border-radius: 0.6rem;
    padding: 0.35rem 0.5rem;
    font: inherit;
  }
  .line {
    position: relative;
    height: 2.6rem;
    margin-top: 0.6rem;
    border-radius: 0.5rem;
    background: var(--secondary);
    cursor: pointer;
    overflow: hidden;
    touch-action: manipulation;
  }
  .piece {
    position: absolute;
    top: 0.5rem;
    bottom: 0.5rem;
    background: var(--accent);
    opacity: 0.75;
    border-radius: 2px;
  }
  .piece.pinned {
    opacity: 1;
  }
  .mark {
    position: absolute;
    top: 0;
    width: 3px;
    height: 0.6rem;
    margin-left: -1px;
    background: var(--danger);
  }
  .future {
    position: absolute;
    top: 0;
    bottom: 0;
    right: 0;
    background: repeating-linear-gradient(45deg, transparent 0 4px, rgb(127 127 127 / 0.15) 4px 8px);
  }
  .cursor {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 2px;
    margin-left: -1px;
    background: var(--text);
  }
  .hours {
    display: flex;
    justify-content: space-between;
    font-size: 0.75rem;
    color: var(--hint);
    margin-top: 0.2rem;
  }
  .hint {
    color: var(--hint);
    font-size: 0.85rem;
  }
  .error {
    color: var(--danger);
  }
  .screen {
    margin-top: 0.5rem;
    aspect-ratio: 16 / 9;
    background: #000;
    border-radius: 0.6rem;
    overflow: hidden;
  }
  .screen.hidden {
    display: none;
  }
  video {
    width: 100%;
    height: 100%;
    display: block;
  }
</style>
