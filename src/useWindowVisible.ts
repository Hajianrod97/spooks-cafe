import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { IS_MOBILE } from "./platform";

/**
 * Whether the main window is on screen. Closing it only hides it (the app lives on in the
 * menu bar), and a login launch starts hidden, so the page can't assume it's being seen.
 * On a phone the shell never hides the window; Android backgrounds the whole app instead, which
 * the page sees as the document going hidden.
 */
export function useWindowVisible() {
  const [visible, setVisible] = useState(true);

  useEffect(() => {
    if (IS_MOBILE) {
      const update = () => setVisible(document.visibilityState === "visible");
      update();
      document.addEventListener("visibilitychange", update);
      return () => document.removeEventListener("visibilitychange", update);
    }
    getCurrentWindow().isVisible().then(setVisible);
    const unlisten = listen<boolean>("window-visible", (e) => setVisible(e.payload));
    return () => {
      unlisten.then((stop) => stop());
    };
  }, []);

  return visible;
}
