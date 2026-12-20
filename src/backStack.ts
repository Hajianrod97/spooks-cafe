/**
 * The layers Android's back button can close (dialogs, menus, decorate mode), most recent last.
 *
 * It listens for the button only while something is open. With no listener, Tauri's fallback calls
 * the activity's `onBackPressed()`, which `MainActivity.kt` turns into moving the app to the
 * background: what back should do once nothing is left to close, and something a page script
 * can't do itself. Without that override, back would quit the app.
 */

type Close = () => void;
/** Starts listening for back presses; returns the function that stops. */
type Listen = (onBack: () => void) => () => void;

export function createBackStack(listen: Listen) {
  // An object per push, so removing one layer can't remove another with the same closer.
  const open: { close: Close }[] = [];
  let unlisten: (() => void) | null = null;

  /** Back: asks the top layer to close. It leaves the stack when it actually closes (see `push`). */
  function closeTop() {
    open[open.length - 1]?.close();
  }

  /** Registers an open layer; call the returned function when it closes, however it closed. */
  function push(close: Close) {
    const layer = { close };
    open.push(layer);
    if (!unlisten) {
      // Unregistering is async, so a listener we've told to stop can still fire. Without the
      // guard it would close a layer opened after it, on top of the new listener closing one.
      let stopped = false;
      const stop = listen(() => {
        if (!stopped) closeTop();
      });
      unlisten = () => {
        stopped = true;
        stop();
      };
    }
    return () => {
      const i = open.indexOf(layer);
      if (i === -1) return;
      open.splice(i, 1);
      if (open.length === 0 && unlisten) {
        unlisten();
        unlisten = null;
      }
    };
  }

  return { push, closeTop };
}
