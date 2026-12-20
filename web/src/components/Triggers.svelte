<script lang="ts">
  import { api, type Trigger, type Triggers } from "../lib/api";
  import { t } from "../lib/i18n.svelte";
  import { failed, isAdmin } from "../lib/state.svelte";

  const all: Trigger[] = ["person", "motion", "sound", "contact"];
  let triggers = $state<Triggers | null>(null);
  let busy = $state(false);

  $effect(() => {
    api<Triggers>("/api/triggers").then((loaded) => (triggers = loaded), failed);
  });

  async function save(chosen: Trigger[] | null) {
    busy = true;
    try {
      triggers = await api<Triggers>("/api/triggers", { method: "PUT", body: { triggers: chosen } });
    } catch (error) {
      failed(error);
    } finally {
      busy = false;
    }
  }

  function toggle(kind: Trigger) {
    if (!triggers) return;
    const on = triggers.triggers.includes(kind);
    void save(on ? triggers.triggers.filter((one) => one !== kind) : [...triggers.triggers, kind]);
  }
</script>

<section class="card">
  <h2>{t("triggers")}</h2>
  {#if triggers}
    <div class="toggles">
      {#each all as kind (kind)}
        <label class="toggle">
          <input type="checkbox" checked={triggers.triggers.includes(kind)} disabled={busy || !isAdmin()} onchange={() => toggle(kind)} />
          <span>{t(`trigger_${kind}`)}</span>
        </label>
      {/each}
    </div>
    <p class="hint">
      {triggers.source === "config" ? t("fromConfig") : t("saved")}
      {#if triggers.source === "saved" && isAdmin()}
        · <button class="link" disabled={busy} onclick={() => save(null)}>{t("resetToConfig")}</button>
      {/if}
    </p>
  {:else}
    <p class="hint">{t("loading")}</p>
  {/if}
</section>

<style>
  .toggles {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.5rem;
  }
  .toggle {
    display: flex;
    gap: 0.5rem;
    align-items: center;
    padding: 0.6rem 0.7rem;
    border-radius: 0.6rem;
    background: var(--secondary);
    min-height: 2.75rem;
  }
  .toggle input {
    flex-shrink: 0;
    width: 1.2rem;
    height: 1.2rem;
    accent-color: var(--accent);
  }
  .hint {
    margin: 0.5rem 0 0;
    color: var(--hint);
    font-size: 0.85rem;
  }
</style>
