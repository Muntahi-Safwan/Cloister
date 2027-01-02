<!--
  @component
  "Waiting on me": people who messaged you in any service that you have not
  opened since. Opening the service clears them; Done and snooze do it by hand.
  Only names are kept (hidden while Veil is on), never message text.
-->
<script lang="ts">
  import Dialog from '$lib/components/common/Dialog.svelte';
  import Icon from '$lib/components/common/Icon.svelte';
  import ServiceAvatar from '$lib/components/services/ServiceAvatar.svelte';
  import { app } from '$lib/stores/app.svelte';
  import type { WaitingItem } from '$lib/types';
  import { timeAgo } from '$lib/utils/format';

  const servicesById = $derived(new Map(app.snapshot.services.map((s) => [s.id, s])));
  const items = $derived(app.snapshot.waiting.filter((w) => servicesById.has(w.serviceId)));
  const now = Date.now();

  /** Which item's snooze menu is open. */
  let snoozing = $state<number | null>(null);

  function minutesUntilTomorrowMorning(): number {
    const today = new Date(Date.now());
    const at = new Date(today.getFullYear(), today.getMonth(), today.getDate() + 1, 9, 0, 0, 0).getTime();
    return Math.max(1, Math.round((at - Date.now()) / 60_000));
  }

  const SNOOZES: [string, () => number][] = [
    ['In 1 hour', () => 60],
    ['In 3 hours', () => 180],
    ['Tomorrow, 9 AM', minutesUntilTomorrowMorning],
  ];

  function who(item: WaitingItem): string {
    if (app.snapshot.veil) return 'Hidden while Veil is on';
    return item.sender ?? 'New message';
  }

  function detail(item: WaitingItem): string {
    const service = servicesById.get(item.serviceId)?.name ?? '';
    if (item.snoozedUntil !== null) {
      const at = new Date(item.snoozedUntil).toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });
      const day = new Date(item.snoozedUntil).toDateString() === new Date().toDateString() ? '' : ' tomorrow';
      return `${service} · reminder${day} at ${at}`;
    }
    const messages = item.count === 1 ? '1 message' : `${item.count} messages`;
    return `${service} · ${messages} · ${timeAgo(item.lastMs, now)}`;
  }

  async function snooze(item: WaitingItem, minutes: number) {
    snoozing = null;
    await app.waitingSnooze(item.id, minutes);
  }
</script>

<Dialog label="Waiting on you" width={560} showClose onclose={() => app.closeDialog()}>
  <div class="panel">
    <header>
      <h2>Waiting on you</h2>
      <p class="lead">
        People who messaged you since you last opened that app. Opening it clears them. Cloister keeps only
        who and when, never what they said.
      </p>
    </header>

    {#if items.length === 0}
      <p class="empty">You're all caught up.</p>
    {:else}
      <ul class="list">
        {#each items as item (item.id)}
          {@const service = servicesById.get(item.serviceId)!}
          <li class="item" class:is-snoozed={item.snoozedUntil !== null}>
            <ServiceAvatar
              name={service.name}
              url={service.url}
              icon={service.icon}
              color={service.color}
              iconUrl={service.iconUrl}
              fallbackUrl={app.catalogIcon(service)}
              size={30}
            />
            <span class="text">
              <span class="title truncate" class:is-veiled={app.snapshot.veil}>{who(item)}</span>
              <span class="meta">{detail(item)}</span>
            </span>
            <span class="actions">
              <button type="button" class="btn small" onclick={() => app.openWaiting(item.serviceId)}
                >Open</button
              >
              <span class="menu-wrap">
                <button
                  type="button"
                  class="icon-btn"
                  title="Remind me later"
                  aria-label="Remind me later"
                  aria-expanded={snoozing === item.id}
                  onclick={() => (snoozing = snoozing === item.id ? null : item.id)}
                >
                  <Icon name="clock" size={16} />
                </button>
                {#if snoozing === item.id}
                  <span class="menu" role="menu">
                    {#each SNOOZES as [label, minutes] (label)}
                      <button type="button" role="menuitem" onclick={() => snooze(item, minutes())}
                        >{label}</button
                      >
                    {/each}
                  </span>
                {/if}
              </span>
              <button
                type="button"
                class="icon-btn"
                title="Done"
                aria-label="Done"
                onclick={() => app.waitingDone(item.id)}
              >
                <Icon name="check" size={16} strokeWidth={2.2} />
              </button>
            </span>
          </li>
        {/each}
      </ul>
      <div class="buttons">
        <button type="button" class="btn" onclick={() => app.waitingClear()}>Clear all</button>
      </div>
    {/if}
  </div>
</Dialog>

<style>
  .panel {
    padding: var(--space-6);
  }

  h2 {
    font-size: 22px;
    font-weight: 600;
  }

  .lead,
  .empty {
    margin-top: var(--space-2);
    color: var(--text-muted);
  }

  .empty {
    margin-top: var(--space-5);
    padding: var(--space-5);
    border: 1px dashed var(--line);
    border-radius: 10px;
    color: var(--text-faint);
    text-align: center;
  }

  .list {
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-height: min(440px, 56vh);
    margin: var(--space-5) 0 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }

  .item {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: 8px 10px;
    border-radius: 10px;
  }

  .item:hover {
    background: var(--bg-active);
  }

  .item.is-snoozed {
    opacity: 0.65;
  }

  .text {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .title {
    font-weight: 600;
  }

  .title.is-veiled {
    color: var(--veil-text);
    font-weight: 500;
  }

  .meta {
    color: var(--text-faint);
    font-size: var(--text-xs);
  }

  .actions {
    display: flex;
    align-items: center;
    gap: 2px;
  }

  .btn.small {
    height: 26px;
    margin-right: 4px;
    padding: 0 10px;
    font-size: 12px;
  }

  .menu-wrap {
    position: relative;
  }

  .menu {
    position: absolute;
    top: calc(100% + 4px);
    right: 0;
    z-index: 2;
    display: flex;
    flex-direction: column;
    min-width: 160px;
    padding: 4px;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--bg-panel);
    box-shadow: var(--shadow-float);
  }

  .menu button {
    padding: 7px 10px;
    border: none;
    border-radius: 7px;
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: var(--text-sm);
    text-align: left;
  }

  .menu button:hover {
    background: var(--bg-hover);
  }

  .buttons {
    display: flex;
    justify-content: flex-end;
    margin-top: var(--space-4);
  }
</style>
