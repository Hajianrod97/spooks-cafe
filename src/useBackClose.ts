import { useEffect, useRef } from "react";
import { onBackButtonPress } from "@tauri-apps/api/app";
import { createBackStack } from "./backStack";
import { IS_MOBILE } from "./platform";

// Registration is async; stopping waits for it, so an unregister never races its own register.
const backStack = createBackStack((onBack) => {
  const listener = onBackButtonPress(onBack);
  return () => {
    listener.then((l) => l.unregister());
  };
});

/**
 * Lets Android's back button close this layer while `active`: the most recently opened layer
 * closes first. A no-op on desktop, which has no back button.
 */
export function useBackClose(close: () => void, active = true) {
  // Kept in a ref so a new `close` each render doesn't re-register (and reorder) the layer.
  const latest = useRef(close);
  latest.current = close;

  useEffect(() => {
    if (!IS_MOBILE || !active) return;
    return backStack.push(() => latest.current());
  }, [active]);
}
