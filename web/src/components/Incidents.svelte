<script lang="ts">
  import { api, type Incident, type IncidentClip, type IncidentStill } from "../lib/api";
  import { dateTime, t } from "../lib/i18n.svelte";
  import { app, failed } from "../lib/state.svelte";

  const PAGE = 20;
  /** A clip covers the incident and half a minute before it, or a minute after its start while it is open. */
  const BEFORE_MS = 30_000;
  const OPEN_MS = 60_000;
  const MAX_MS = 3_600_000;

  let incidents = $state<Incident[]>([]);
  let loaded = $state(false);
  let more = $state(false);
  let clip = $state<{ id: number; camera: string; url: string } | null>(null);
  /** The still shown large, by the incident it belongs to. */
  let shown = $state<{ id: number; still: IncidentStill } | null>(null);

  async function load(before?: number) {
    try {
      const page = await api<Incident[]>(`/api/incidents?limit=${PAGE}${before ? `&before=${before}` : ""}`);
      incidents = before ? [...incidents, ...page] : page;
      more = page.length === PAGE;
      loaded = true;
    } catch (error) {
      failed(error);
    }
  }

  $effect(() => {
    void load();
    const timer = setInterval(() => void load(), 30_000);
    return () => clearInterval(timer);
  });

  function show(incident: Incident, camera: string) {
    const from = incident.opened_at - BEFORE_MS;
    const to = Math.min(incident.closed_at ?? incident.opened_at + OPEN_MS, from + MAX_MS);
    clip = { id: incident.id, camera, url: `/api/cameras/${encodeURIComponent(camera)}/clip?from=${from}&to=${to}` };
  }

  /** The clip the incident sent: the same span the alert carried. */
  function replay(incident: Incident, sent: IncidentClip) {
    const url = `/api/cameras/${encodeURIComponent(sent.camera)}/clip?from=${sent.from}&to=${sent.to}`;
    clip = { id: incident.id, camera: sent.camera, url };
  }
</script>

<section class="card">
  <h2>{t("incidents")}</h2>
  {#if !loaded}
    <p class="hint">{t("loading")}</p>
  {:else if incidents.length === 0}
    <p class="hint">{t("noIncidents")}</p>
  {:else}
    <ul>
      {#each incidents as incident (incident.id)}
        <li data-severity={incident.severity}>
          <div class="line">
            <strong>{dateTime(incident.opened_at)}</strong>
            <span class="badge">{incident.severity}</span>
            {#if incident.kind}<span class="hint">{t(`kind_${incident.kind}`)}</span>{/if}
            <span class="hint">{incident.closed_at ? t("closed") : t("open")}</span>
          </div>
          {#if incident.summary}<p>{incident.summary}</p>{/if}
          {#if incident.acked_by && incident.acked_at}
            <p class="hint">{t("ackedBy", { name: incident.acked_by, time: dateTime(incident.acked_at) })}</p>
          {/if}
          {#if incident.disarmed_by && incident.disarmed_at}
            <p class="hint">{t("disarmedBy", { name: incident.disarmed_by, time: dateTime(incident.disarmed_at) })}</p>
          {/if}
          {#if incident.stills?.length}
            <div class="stills">
              {#each incident.stills as still (still.id)}
                <button
                  class={["thumb", { chosen: shown?.still.id === still.id }]}
                  title={t("still", { camera: still.camera, time: dateTime(still.at) })}
                  onclick={() => (shown = shown?.still.id === still.id ? null : { id: incident.id, still })}
                >
                  <img src={`/api/stills/${still.id}`} alt={t("still", { camera: still.camera, time: dateTime(still.at) })} loading="lazy" />
                </button>
              {/each}
            </div>
          {/if}
          {#if shown?.id === incident.id}
            <div class="still">
              <img
                src={`/api/stills/${shown.still.id}`}
                alt={t("still", { camera: shown.still.camera, time: dateTime(shown.still.at) })}
                onerror={() => failed(new Error(t("stillFailed")))}
              />
              <p class="hint">{t("still", { camera: shown.still.camera, time: dateTime(shown.still.at) })}</p>
              <div class="clips">
                <a class="plain" href={`/api/stills/${shown.still.id}`} download={`${shown.still.camera}-${shown.still.at}.jpg`}>{t("download")}</a>
                <button class="plain" onclick={() => (shown = null)}>{t("closeClip")}</button>
              </div>
            </div>
          {/if}
          <div class="clips">
            {#each incident.clips ?? [] as sent (sent.camera + sent.from)}
              <button class="plain" onclick={() => replay(incident, sent)}>🎞 {sent.camera} · {dateTime(sent.from)}</button>
            {/each}
            {#each app.cameras as camera (camera.name)}
              <button class="plain" onclick={() => show(incident, camera.name)}>🎬 {t("clip", { camera: camera.name })}</button>
            {/each}
          </div>
          {#if clip?.id === incident.id}
            <div class="player">
              <!-- svelte-ignore a11y_media_has_caption -->
              <video src={clip.url} controls playsinline autoplay onerror={() => failed(new Error(t("clipFailed")))}></video>
              <div class="clips">
                <a class="plain" href={clip.url} download>{t("download")}</a>
                <button class="plain" onclick={() => (clip = null)}>{t("closeClip")}</button>
              </div>
            </div>
          {/if}
        </li>
      {/each}
    </ul>
    {#if more}
      <button class="plain" onclick={() => load(incidents[incidents.length - 1]?.opened_at)}>{t("more")}</button>
    {/if}
  {/if}
</section>

<style>
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }
  li {
    padding: 0.6rem 0.7rem;
    border-radius: 0.6rem;
    background: var(--secondary);
    border-left: 4px solid var(--hint);
  }
  li[data-severity="high"],
  li[data-severity="warning"] {
    border-left-color: var(--warn);
  }
  li[data-severity="critical"] {
    border-left-color: var(--danger);
  }
  .line {
    display: flex;
    gap: 0.5rem;
    align-items: baseline;
    flex-wrap: wrap;
  }
  .badge {
    font-size: 0.75rem;
    text-transform: uppercase;
  }
  p {
    margin: 0.3rem 0;
  }
  .hint {
    color: var(--hint);
    font-size: 0.85rem;
  }
  .clips {
    display: flex;
    gap: 0.4rem;
    flex-wrap: wrap;
    margin-top: 0.4rem;
  }
  li :global(button.plain),
  li :global(a.plain) {
    background: var(--card);
  }
  .stills {
    display: flex;
    gap: 0.4rem;
    overflow-x: auto;
    margin-top: 0.4rem;
  }
  .thumb {
    flex: none;
    padding: 0;
    border: 2px solid transparent;
    border-radius: 0.4rem;
    background: none;
    line-height: 0;
    cursor: pointer;
  }
  .thumb.chosen {
    border-color: var(--accent);
  }
  .thumb img {
    width: 6rem;
    height: 3.4rem;
    object-fit: cover;
    border-radius: 0.3rem;
    background: #000;
  }
  .still {
    margin: 0.5rem 0 0;
  }
  .still img {
    width: 100%;
    border-radius: 0.5rem;
    background: #000;
  }
  .player video {
    width: 100%;
    margin-top: 0.5rem;
    border-radius: 0.5rem;
    background: #000;
  }
</style>
