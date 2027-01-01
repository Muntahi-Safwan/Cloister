<!--
  @component
  Title-bar button for "Waiting on you", with how many people are waiting.
  Shown only when someone is.
-->
<script lang="ts">
  import Icon from '$lib/components/common/Icon.svelte';
  import { app } from '$lib/stores/app.svelte';
</script>

{#if app.waitingCount > 0}
  <button
    type="button"
    class="icon-btn waiting"
    title="Waiting on you"
    aria-label="{app.waitingCount} waiting on you"
    onclick={() => app.openDialog('waiting')}
  >
    <Icon name="reply" size={16} />
    <span class="count mono" aria-hidden="true">{app.waitingCount > 99 ? '99+' : app.waitingCount}</span>
  </button>
{/if}

<style>
  .waiting {
    position: relative;
  }

  .count {
    position: absolute;
    top: 3px;
    right: 1px;
    min-width: 15px;
    height: 15px;
    padding: 0 3px;
    border-radius: 999px;
    background: var(--accent);
    color: var(--accent-ink);
    font-size: 9.5px;
    font-weight: 700;
    line-height: 15px;
    text-align: center;
  }
</style>
