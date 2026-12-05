<!--
  @component
  A one-time question for people who installed Cloister before update checks
  became opt-in: their checks were turned off on upgrade, so they decide here.
  New users answer the same question in the welcome guide instead.
-->
<script lang="ts">
  import { app } from '$lib/stores/app.svelte';

  const show = $derived(
    app.ready &&
      app.snapshot.settings.onboarded &&
      !app.snapshot.settings.updateChoiceMade &&
      !app.snapshot.locked,
  );
</script>

{#if show}
  <div
    class="ask"
    role="group"
    aria-label="Update checks"
    title="Cloister would ask GitHub every few hours whether a newer release exists. Nothing about you is sent."
  >
    <span>Check for updates?</span>
    <button type="button" class="yes" onclick={() => app.chooseUpdateChecks(true)}>Turn on</button>
    <button type="button" class="no" onclick={() => app.chooseUpdateChecks(false)}>No</button>
  </div>
{/if}

<style>
  .ask {
    display: flex;
    flex: none;
    align-items: center;
    gap: 4px;
    height: 26px;
    padding: 0 3px 0 11px;
    border: 1px solid var(--line);
    border-radius: 999px;
    background: var(--bg-panel);
    color: var(--text-muted);
    font-size: 12px;
    white-space: nowrap;
  }

  .ask span {
    padding-right: 4px;
  }

  button {
    height: 20px;
    padding: 0 9px;
    border: none;
    border-radius: 999px;
    background: transparent;
    color: var(--text-muted);
    font: inherit;
  }

  button:hover {
    background: var(--bg-hover);
    color: var(--text);
  }

  .yes {
    background: color-mix(in srgb, var(--accent) 16%, transparent);
    color: var(--accent-text);
    font-weight: 600;
  }
</style>
