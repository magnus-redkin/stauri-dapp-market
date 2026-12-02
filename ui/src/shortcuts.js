/**
 * Shortcuts the page cannot act on itself.
 *
 * A cross-origin frame sees the keyboard first: Ctrl+Q pressed over the plugin
 * never reaches Stauri's window, so the keystroke is forwarded over the same
 * bridge the theme uses. The message carries a name, not code, and the host
 * accepts it only from the frame that is open.
 */
export function initShortcuts() {
  window.addEventListener(
    'keydown',
    (event) => {
      const mod = event.ctrlKey || event.metaKey;
      if (!mod || event.altKey || String(event.key).toLowerCase() !== 'q') return;
      event.preventDefault();
      window.parent.postMessage({ protocol: 2, type: 'shortcut', name: 'close' }, '*');
    },
    true,
  );
}
