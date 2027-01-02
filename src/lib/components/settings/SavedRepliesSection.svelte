<!--
  @component
  Saved replies: a shortcut word and the text it turns into. Typing `;word`
  and then Space in any service swaps in the text. Saved to replies.json.
-->
<script lang="ts">
  import { onMount } from 'svelte';

  import { backend, errorMessage } from '$lib/api/backend';
  import Icon from '$lib/components/common/Icon.svelte';
  import type { SavedReply } from '$lib/types';

  let rows = $state<SavedReply[]>([]);
  let saved = $state('');
  let error = $state<string | null>(null);
  let status = $state<string | null>(null);

  const dirty = $derived(JSON.stringify(rows) !== saved);

  onMount(async () => {
    try {
      const list = await backend.getSavedReplies();
      rows = list;
      saved = JSON.stringify(list);
    } catch (e) {
      error = errorMessage(e);
    }
  });

  function add() {
    rows = [...rows, { trigger: '', text: '' }];
  }

  function remove(index: number) {
    rows = rows.filter((_, i) => i !== index);
  }

  async function save() {
    error = null;
    status = null;
    try {
      const list = await backend.setSavedReplies(rows.map((r) => ({ trigger: r.trigger, text: r.text })));
      rows = list;
      saved = JSON.stringify(list);
      status = 'Saved';
    } catch (e) {
      error = errorMessage(e);
    }
  }
</script>

<p class="hint">
  Type <span class="mono">;word</span> and then Space in any chat, and Cloister swaps in the text. One set works
  in every service. Saved on this computer only.
</p>

{#if rows.length > 0}
  <ul class="rows">
    {#each rows as row, index (index)}
      <li class="row">
        <label class="trigger">
          <span class="prefix mono" aria-hidden="true">;</span>
          <input
            class="input mono"
            type="text"
            maxlength="24"
            placeholder="bank"
            aria-label="Shortcut word"
            bind:value={row.trigger}
          />
        </label>
        <textarea
          class="input text"
          rows="2"
          maxlength="2000"
          placeholder="The text it turns into"
          aria-label="Reply text for ;{row.trigger || 'word'}"
          bind:value={row.text}
        ></textarea>
        <button
          type="button"
          class="icon-btn"
          title="Remove"
          aria-label="Remove"
          onclick={() => remove(index)}
        >
          <Icon name="trash" size={15} />
        </button>
      </li>
    {/each}
  </ul>
{/if}

{#if error}<p class="error" role="alert">{error}</p>{/if}

<div class="buttons">
  <button type="button" class="btn" onclick={add}>Add a saved reply</button>
  <button type="button" class="btn btn-primary" disabled={!dirty} onclick={save}>
    {dirty ? 'Save replies' : (status ?? 'Saved')}
  </button>
</div>

<style>
  .hint {
    margin-bottom: var(--space-3);
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .rows {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0 0 var(--space-3);
    padding: 0;
    list-style: none;
  }

  .row {
    display: grid;
    grid-template-columns: 140px 1fr auto;
    align-items: start;
    gap: var(--space-2);
  }

  .trigger {
    position: relative;
    display: block;
  }

  .prefix {
    position: absolute;
    top: 50%;
    left: 10px;
    color: var(--text-faint);
    transform: translateY(-50%);
    pointer-events: none;
  }

  .trigger .input {
    width: 100%;
    padding-left: 20px;
  }

  .text {
    min-height: 38px;
    resize: vertical;
  }

  .error {
    margin-bottom: var(--space-2);
    color: var(--danger);
    font-size: var(--text-sm);
  }

  .buttons {
    display: flex;
    gap: var(--space-2);
  }
</style>
