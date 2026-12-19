<script lang="ts">
  type Health = { status: string; version: string };

  let health = $state<Health | null>(null);
  let failed = $state(false);

  $effect(() => {
    fetch("/health")
      .then((response) => (response.ok ? response.json() : Promise.reject(new Error(String(response.status)))))
      .then((body: Health) => (health = body))
      .catch(() => (failed = true));
  });
</script>

<main>
  <h1>Sentinela</h1>
  {#if health}
    <p>The service is {health.status}, version {health.version}.</p>
  {:else if failed}
    <p>The service doesn't answer.</p>
  {:else}
    <p>Checking the service…</p>
  {/if}
</main>

<style>
  main {
    font-family: system-ui, sans-serif;
    max-width: 40rem;
    margin: 4rem auto;
    padding: 0 1rem;
  }
</style>
