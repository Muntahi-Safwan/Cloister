/**
 * Typed wrappers around the backend commands and events.
 *
 * Components never call `invoke` directly; everything goes through this
 * module so command names and payload shapes live in one place.
 */

import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { getCurrentWebview } from '@tauri-apps/api/webview';

import type {
  AppSettings,
  BackgroundMode,
  ContentBounds,
  HeldNotification,
  HistoryItem,
  IconKind,
  MemoryReport,
  MuteDuration,
  NewService,
  Recipe,
  SavedReply,
  ShortcutAction,
  Snapshot,
  ZoomStep,
} from '$lib/types';

const SNAPSHOT_EVENT = 'cloister://snapshot';
const SHORTCUT_EVENT = 'cloister://shortcut';

export const backend = {
  getSnapshot: () => invoke<Snapshot>('get_snapshot'),
  listCatalog: () => invoke<Recipe[]>('list_catalog'),

  addService: (input: NewService) => invoke<Snapshot>('add_service', { input }),
  removeService: (id: string) => invoke<Snapshot>('remove_service', { id }),
  reorderServices: (ids: string[]) => invoke<Snapshot>('reorder_services', { ids }),
  activateService: (id: string) => invoke<Snapshot>('activate_service', { id }),
  reloadService: (id: string) => invoke<void>('reload_service', { id }),
  setServiceIcon: (id: string, icon: IconKind) => invoke<Snapshot>('set_service_icon', { id, icon }),
  renameService: (id: string, name: string) => invoke<Snapshot>('rename_service', { id, name }),
  muteService: (id: string, duration: MuteDuration) => invoke<Snapshot>('mute_service', { id, duration }),
  sleepService: (id: string) => invoke<Snapshot>('sleep_service', { id }),
  setServiceBackground: (id: string, mode: BackgroundMode) =>
    invoke<Snapshot>('set_service_background', { id, mode }),
  /** Hides or shows the sender and message in a service's notifications. */
  setServiceHidePreviews: (id: string, hide: boolean) =>
    invoke<Snapshot>('set_service_hide_previews', { id, hide }),
  /** Opens the find bar in the active service. */
  findInPage: () => invoke<void>('find_in_page'),
  zoomService: (id: string, step: ZoomStep) => invoke<Snapshot>('zoom_service', { id, step }),
  openServiceExternally: (id: string) => invoke<void>('open_service_externally', { id }),

  setContentBounds: (bounds: ContentBounds) => invoke<void>('set_content_bounds', { bounds }),
  setOverlayOpen: (open: boolean) => invoke<void>('set_overlay_open', { open }),

  setPresenting: (on: boolean) => invoke<Snapshot>('set_presenting', { on }),
  setVeil: (on: boolean) => invoke<Snapshot>('set_veil', { on }),
  startFocus: (minutes?: number) => invoke<Snapshot>('start_focus', { minutes }),
  endFocus: () => invoke<HeldNotification[]>('end_focus'),
  updateSettings: (settings: AppSettings) => invoke<Snapshot>('update_settings', { settings }),
  sendTestNotification: () => invoke<void>('send_test_notification'),

  lockNow: () => invoke<Snapshot>('lock_now'),
  /** Shows the Windows Hello prompt; resolves to whether Cloister unlocked. */
  unlock: () => invoke<boolean>('unlock'),
  /** Checks the Cloister PIN; resolves to whether Cloister unlocked. */
  unlockWithPin: (pin: string) => invoke<boolean>('unlock_with_pin', { pin }),
  /** Sets or changes the Cloister PIN. `current` is needed when one is set. */
  setPin: (current: string | null, pin: string) => invoke<Snapshot>('set_pin', { current, pin }),
  /** Removes the Cloister PIN and turns app lock off. */
  removePin: (current: string) => invoke<Snapshot>('remove_pin', { current }),
  getHistory: () => invoke<HistoryItem[]>('get_history'),
  clearHistory: () => invoke<Snapshot>('clear_history'),
  openDownload: (id: number) => invoke<void>('open_download', { id }),
  revealDownload: (id: number) => invoke<void>('reveal_download', { id }),
  clearDownloads: () => invoke<Snapshot>('clear_downloads'),
  getSavedReplies: () => invoke<SavedReply[]>('get_saved_replies'),
  setSavedReplies: (replies: SavedReply[]) => invoke<SavedReply[]>('set_saved_replies', { replies }),
  waitingDone: (id: number) => invoke<Snapshot>('waiting_done', { id }),
  waitingSnooze: (id: number, minutes: number) => invoke<Snapshot>('waiting_snooze', { id, minutes }),
  waitingClear: () => invoke<Snapshot>('waiting_clear'),
  serviceMemory: () => invoke<MemoryReport>('service_memory'),
  eraseServiceData: (id: string) => invoke<Snapshot>('erase_service_data', { id }),
  eraseAllData: () => invoke<Snapshot>('erase_all_data'),

  onSnapshot: (handler: (snapshot: Snapshot) => void): Promise<UnlistenFn> =>
    listen<Snapshot>(SNAPSHOT_EVENT, (event) => handler(event.payload)),
  onShortcut: (handler: (action: ShortcutAction) => void): Promise<UnlistenFn> =>
    listen<ShortcutAction>(SHORTCUT_EVENT, (event) => handler(event.payload)),

  /** Files dragged over Cloister's own UI, with the cursor in CSS pixels. */
  onFileDrag: (
    handler: (kind: 'over' | 'drop' | 'leave', point: { x: number; y: number } | null) => void,
  ): Promise<UnlistenFn> =>
    getCurrentWebview().onDragDropEvent((event) => {
      const p = event.payload;
      if (p.type === 'leave') return handler('leave', null);
      const ratio = window.devicePixelRatio || 1;
      handler(p.type === 'drop' ? 'drop' : 'over', { x: p.position.x / ratio, y: p.position.y / ratio });
    }),
  /** Hands the files just dropped on a tile to that service (the backend knows which files). */
  dropFilesOnService: (id: string) => invoke<number>('drop_files_on_service', { id }),
  /** Whether a service page took files dropped on its tile. */
  onDropResult: (
    handler: (result: { serviceId: string; accepted: boolean; count: number }) => void,
  ): Promise<UnlistenFn> =>
    listen<{ serviceId: string; accepted: boolean; count: number }>('drop-result', (event) =>
      handler(event.payload),
    ),
};

/** Turns any thrown value into a message suitable for the UI. */
export function errorMessage(error: unknown): string {
  if (typeof error === 'string') return error;
  if (error instanceof Error) return error.message;
  return 'Something went wrong. Please try again.';
}
