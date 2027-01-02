// @vitest-environment happy-dom
/**
 * Tests for the service bridge, run in a simulated browser DOM.
 * The bridge is loaded the same way the backend injects it: source + `(config);`.
 */
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';

import source from './bridge.js?raw';

type Invoke = ReturnType<typeof vi.fn>;

type Config = { veil: boolean; veilSelectors: string[]; revealOnHover: boolean; hosts?: string[] };

/** What the page's own `window.open` returned to the bridge (the browser's real one). */
const nativeOpen = vi.fn((url?: string) => ({
  location: { href: url ?? 'about:blank' },
  document: { title: 'real' },
}));

function loadBridge(config: Config): Invoke {
  const invoke = vi.fn(() => Promise.resolve());
  window.open = nativeOpen as unknown as typeof window.open;
  (window as unknown as { __TAURI_INTERNALS__: unknown }).__TAURI_INTERNALS__ = { invoke };
  // Same substitution the backend performs (src/runtime/inject.rs).
  const script = source.replace('})(__CLOISTER_CONFIG__);', `})(${JSON.stringify(config)});`);
  // Bind `window` explicitly: the test environment's global object is not the DOM window.
  new Function('window', script)(window);
  return invoke;
}

const veilText = () =>
  [
    ...[...document.adoptedStyleSheets].flatMap((s) => [...s.cssRules].map((r) => r.cssText)),
    document.getElementById('cloister-veil')?.textContent ?? '',
  ].join('\n');

const api = () =>
  (window as unknown as { __CLOISTER__: { setVeil: (on: boolean) => void; find: () => void } }).__CLOISTER__;

// The find bar uses a closed shadow root; keep a handle to it for the tests.
let findRoot: ShadowRoot | null = null;
const attachShadow = Element.prototype.attachShadow;
Element.prototype.attachShadow = function (init: ShadowRootInit) {
  const root = attachShadow.call(this, init);
  if (this.localName === 'cloister-find') findRoot = root;
  return root;
};

const findInput = () => findRoot?.querySelector('input') as HTMLInputElement;
const findCount = () => findRoot?.querySelector('.count')?.textContent ?? '';
const findHost = () => document.querySelector('cloister-find');
const press = (key: string, init: KeyboardEventInit = {}) =>
  findInput().dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, ...init }));
const search = (query: string) => {
  findInput().value = query;
  press('Enter');
};

describe('bridge', () => {
  // The bridge installs itself once per window (like a real page), so load it once.
  let invoke: Invoke;

  beforeAll(() => {
    invoke = loadBridge({
      veil: false,
      veilSelectors: ['#pane-side'],
      revealOnHover: true,
      hosts: ['whatsapp.com', 'whatsapp.net'],
    });
  });

  beforeEach(() => {
    document.body.innerHTML = '<div id="pane-side">chats</div>';
    sessionStorage.clear();
    api().setVeil(false);
    invoke.mockClear();
    nativeOpen.mockClear();
  });

  it('forwards notifications and reports permission as granted', () => {
    const Shim = (window as unknown as { Notification: typeof Notification }).Notification;
    expect(Shim.permission).toBe('granted');
    new Shim('Ayesha', { body: 'hello' });
    expect(invoke).toHaveBeenCalledWith('bridge_notify', { title: 'Ayesha', body: 'hello' });
  });

  it('blurs a region without list items as a whole, with hover-to-peek', () => {
    api().setVeil(true);
    expect(veilText()).toMatch(/#pane-side\s*\{/);
    expect(veilText()).toContain('#pane-side:hover');
    api().setVeil(false);
    expect(veilText()).not.toContain('blur');
  });

  it('blurs list regions item by item so hovering reveals one row', () => {
    document.body.innerHTML =
      '<div id="pane-side"><div role="listitem">Ayesha</div><div role="listitem">Design team</div></div>';
    api().setVeil(true);
    const css = veilText();
    expect(css).toContain('#pane-side :is(');
    expect(css).toContain(':not(:is(');
    expect(css).toMatch(/\):hover/);
    expect(css).not.toMatch(/#pane-side\s*\{/);

    // happy-dom cannot evaluate `:not(:is(...) *)`; the selector was verified in Chrome
    // (the WebView2 engine) to match each top-level row once and skip nested items.
  });

  it('falls back to blurring the whole page when regions are missing', () => {
    document.body.innerHTML = '<main>a redesigned page</main>';
    api().setVeil(true);
    expect(veilText()).toContain('body');
    expect(veilText()).not.toContain(':hover');
  });

  it('remembers Veil across reloads of the tab', () => {
    api().setVeil(true);
    expect(sessionStorage.getItem('__cloisterVeil')).toBe('1');
  });

  it('forwards only Cloister shortcuts', () => {
    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'P', ctrlKey: true, shiftKey: true }));
    window.dispatchEvent(new KeyboardEvent('keydown', { key: '2', ctrlKey: true }));
    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'k', ctrlKey: true }));
    expect(invoke).toHaveBeenCalledWith('bridge_shortcut', { action: 'veil' });
    expect(invoke).toHaveBeenCalledWith('bridge_shortcut', { action: 'switch:2' });
    window.dispatchEvent(new KeyboardEvent('keydown', { key: '=', ctrlKey: true }));
    expect(invoke).toHaveBeenCalledWith('bridge_shortcut', { action: 'zoom:in' });
    expect(invoke).not.toHaveBeenCalledWith('bridge_shortcut', { action: 'palette' });
    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'j', ctrlKey: true }));
    expect(invoke).toHaveBeenCalledWith('bridge_shortcut', { action: 'next-unread' });
    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', ctrlKey: true }));
    expect(invoke).toHaveBeenCalledWith('bridge_shortcut', { action: 'previous' });
    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'S', ctrlKey: true, shiftKey: true }));
    expect(invoke).toHaveBeenCalledWith('bridge_shortcut', { action: 'present' });
  });

  describe('saved replies', () => {
    type ReplyApi = { setReplyTriggers: (list: string[]) => void };
    const replies = () => api() as unknown as ReplyApi;
    const typeInto = (el: HTMLTextAreaElement, value: string) => {
      el.value = value;
      el.focus();
      el.setSelectionRange(value.length, value.length);
    };
    const pressSpace = (el: HTMLElement) =>
      el.dispatchEvent(new KeyboardEvent('keydown', { key: ' ', bubbles: true, cancelable: true }));

    beforeEach(() => {
      replies().setReplyTriggers(['bank', 'intro']);
      invoke.mockImplementation((command: string) =>
        Promise.resolve(command === 'bridge_saved_reply' ? 'Account 123' : undefined),
      );
    });

    it('swaps a trigger for the saved text when Space follows it', async () => {
      document.body.innerHTML = '<textarea id="box"></textarea>';
      const box = document.getElementById('box') as HTMLTextAreaElement;
      typeInto(box, 'My details: ;bank');
      pressSpace(box);
      await Promise.resolve();
      await Promise.resolve();
      expect(invoke).toHaveBeenCalledWith('bridge_saved_reply', { trigger: 'bank' });
      expect(box.value).toBe('My details: Account 123');
    });

    it('leaves unknown words, mid-word semicolons and other keys alone', async () => {
      document.body.innerHTML = '<textarea id="box"></textarea>';
      const box = document.getElementById('box') as HTMLTextAreaElement;
      for (const text of ['see ;nope', 'a;bank', 'plain']) {
        typeInto(box, text);
        pressSpace(box);
      }
      typeInto(box, ';bank');
      box.dispatchEvent(new KeyboardEvent('keydown', { key: 'a', bubbles: true }));
      await Promise.resolve();
      expect(invoke).not.toHaveBeenCalledWith('bridge_saved_reply', expect.anything());
    });

    it('never learns the reply text until a trigger is typed', () => {
      expect(JSON.stringify(api())).not.toContain('Account 123');
    });
  });

  describe('files dropped on the sidebar tile', () => {
    type DropApi = {
      dropChunk: (token: string, index: number, chunk: string) => void;
      dropFiles: (token: string, list: { name: string; type: string }[]) => Promise<void>;
    };
    const drop = () => api() as unknown as DropApi;
    const b64 = (text: string) => btoa(text);

    it('drops the files on the page when the page takes drops', async () => {
      let got: File[] = [];
      const done = new AbortController();
      const { signal } = done;
      document.body.addEventListener('dragover', (e) => e.preventDefault(), { signal });
      document.body.addEventListener(
        'drop',
        (e) => {
          e.preventDefault();
          got = [...((e as DragEvent).dataTransfer?.files ?? [])];
        },
        { signal },
      );
      drop().dropChunk('t1', 0, b64('hello '));
      drop().dropChunk('t1', 0, b64('world'));
      drop().dropChunk('t1', 1, b64('%PDF'));
      await drop().dropFiles('t1', [
        { name: 'note.txt', type: 'text/plain' },
        { name: 'a.pdf', type: 'application/pdf' },
      ]);
      expect(got.map((f) => [f.name, f.type])).toEqual([
        ['note.txt', 'text/plain'],
        ['a.pdf', 'application/pdf'],
      ]);
      expect(await got[0].text()).toBe('hello world');
      expect(invoke).toHaveBeenCalledWith('bridge_drop_result', { accepted: true, count: 2 });
      done.abort();
    });

    it("falls back to the page's file picker when nothing takes the drop", async () => {
      document.body.innerHTML = '<input type="file" id="pick" />';
      const input = document.getElementById('pick') as HTMLInputElement;
      const changed = vi.fn();
      input.addEventListener('change', changed);
      drop().dropChunk('t2', 0, b64('x'));
      await drop().dropFiles('t2', [{ name: 'x.png', type: 'image/png' }]);
      expect(changed).toHaveBeenCalled();
      expect(input.files?.[0]?.name).toBe('x.png');
      expect(invoke).toHaveBeenCalledWith('bridge_drop_result', { accepted: true, count: 1 });
    });

    it('says when the page took nothing', async () => {
      drop().dropChunk('t3', 0, b64('x'));
      await drop().dropFiles('t3', [{ name: 'x.bin', type: '' }]);
      expect(invoke).toHaveBeenCalledWith('bridge_drop_result', { accepted: false, count: 1 });
    });
  });

  describe('find in page', () => {
    beforeEach(() => {
      document.body.innerHTML =
        '<p>Invoice for Ayesha</p><p>Second invoice</p><script>var invoice = 1;</script><p>Other</p>';
      findHost()?.remove();
    });

    it('opens on Ctrl+F inside the page without asking Cloister', () => {
      window.dispatchEvent(new KeyboardEvent('keydown', { key: 'f', ctrlKey: true }));
      expect(findHost()).not.toBeNull();
      expect(invoke).not.toHaveBeenCalled();
    });

    it('counts matches case-insensitively, skipping scripts', () => {
      api().find();
      search('INVOICE');
      expect(findCount()).toBe('1 of 2');
    });

    it('moves forward and back through matches, wrapping around', () => {
      api().find();
      search('invoice');
      press('Enter');
      expect(findCount()).toBe('2 of 2');
      press('Enter');
      expect(findCount()).toBe('1 of 2');
      press('Enter', { shiftKey: true });
      expect(findCount()).toBe('2 of 2');
    });

    it('says when nothing matches', () => {
      api().find();
      search('nothing like this');
      expect(findCount()).toBe('No results');
    });

    it('searches again after the page changes', () => {
      api().find();
      search('invoice');
      document.body.innerHTML = '<p>invoice one</p><p>invoice two</p><p>invoice three</p>';
      press('Enter');
      expect(findCount()).toBe('1 of 3');
    });

    it('closes with Escape and keeps typing away from the site', () => {
      const siteKeys = vi.fn();
      document.addEventListener('keydown', siteKeys);
      api().find();
      press('a');
      expect(siteKeys).not.toHaveBeenCalled();
      press('Escape');
      expect(findHost()).toBeNull();
      document.removeEventListener('keydown', siteKeys);
    });
  });

  describe('links', () => {
    const link = (href: string, target = '_blank') => {
      document.body.innerHTML = `<a href="${href}" target="${target}"><span>open</span></a>`;
      return document.querySelector('span') as HTMLElement;
    };
    /**
     * Clicks `el` and reports whether the bridge took the click over. If the
     * click reaches the link, the test cancels it so the test DOM does not
     * try to load the page.
     */
    const click = (el: Element, init: MouseEventInit = {}) => {
      const event = new MouseEvent('click', { bubbles: true, cancelable: true, button: 0, ...init });
      let reached = false;
      let preventedBefore = false;
      const stop = (e: Event) => {
        reached = true;
        preventedBefore = e.defaultPrevented;
        e.preventDefault();
      };
      el.addEventListener('click', stop, { once: true });
      el.dispatchEvent(event);
      el.removeEventListener('click', stop);
      return { defaultPrevented: reached ? preventedBefore : event.defaultPrevented };
    };
    const opened = () => invoke.mock.calls.filter(([command]) => command === 'bridge_open_link');

    it('opens new-tab links to other sites in the default browser', () => {
      const event = click(link('https://example.com/article'));
      expect(event.defaultPrevented).toBe(true);
      expect(opened()).toEqual([['bridge_open_link', { url: 'https://example.com/article' }]]);
    });

    it('leaves links on the service itself alone', () => {
      const event = click(link('https://web.whatsapp.com/some/page'));
      expect(event.defaultPrevented).toBe(false);
      expect(opened()).toHaveLength(0);
    });

    it('leaves same-tab links alone, so sign-in pages keep working', () => {
      const event = click(link('https://accounts.example.com/login', '_self'));
      expect(event.defaultPrevented).toBe(false);
      expect(opened()).toHaveLength(0);
    });

    it('opens Ctrl-clicked and middle-clicked links outside', () => {
      click(link('https://example.com/a', ''), { ctrlKey: true });
      const middle = new MouseEvent('auxclick', { bubbles: true, cancelable: true, button: 1 });
      link('https://example.com/b', '').dispatchEvent(middle);
      expect(middle.defaultPrevented).toBe(true);
      expect(opened().map(([, args]) => (args as { url: string }).url)).toEqual([
        'https://example.com/a',
        'https://example.com/b',
      ]);
    });

    it('opens the real destination of wrapped links', () => {
      click(link('https://www.google.com/url?q=https%3A%2F%2Fexample.com%2Fx&sa=D'));
      click(link('https://l.facebook.com/l.php?u=https%3A%2F%2Fnews.example%2F'));
      expect(opened().map(([, args]) => (args as { url: string }).url)).toEqual([
        'https://example.com/x',
        'https://news.example/',
      ]);
    });

    it('sends window.open to other sites to the browser and returns no window', () => {
      expect(window.open('https://example.com/', '_blank', 'noopener')).toBeNull();
      expect(opened()).toEqual([['bridge_open_link', { url: 'https://example.com/' }]]);
      expect(nativeOpen).not.toHaveBeenCalled();
    });

    it('keeps window.open on the service inside Cloister', () => {
      window.open('https://web.whatsapp.com/popup');
      expect(nativeOpen).toHaveBeenCalledWith('https://web.whatsapp.com/popup', undefined, undefined);
      expect(opened()).toHaveLength(0);
    });

    it('follows a blank window to its address', () => {
      const popup = window.open() as Window;
      popup.location.href = 'https://example.com/later';
      expect(opened()).toEqual([['bridge_open_link', { url: 'https://example.com/later' }]]);
      expect(nativeOpen).not.toHaveBeenCalled();

      // Sites also assign the address to `location` directly.
      const other = window.open('') as unknown as { location: string };
      other.location = 'https://web.whatsapp.com/inside';
      expect(nativeOpen).toHaveBeenCalledWith('https://web.whatsapp.com/inside', undefined, undefined);
    });

    it('opens a real window when a blank one is written into', () => {
      const popup = window.open() as Window;
      expect(popup.document).toEqual({ title: 'real' });
      expect(nativeOpen).toHaveBeenCalledWith('about:blank', undefined, undefined);
      expect(opened()).toHaveLength(0);
    });

    it('does nothing for pages acting without a user click', () => {
      Object.defineProperty(navigator, 'userActivation', { value: { isActive: false }, configurable: true });
      try {
        window.open('https://example.com/');
        const event = click(link('https://example.com/'));
        expect(opened()).toHaveLength(0);
        expect(event.defaultPrevented).toBe(false);
        expect(nativeOpen).toHaveBeenCalledWith('https://example.com/', undefined, undefined);
      } finally {
        delete (navigator as unknown as { userActivation?: unknown }).userActivation;
      }
    });
  });
});
