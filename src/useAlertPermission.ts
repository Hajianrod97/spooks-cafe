import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { AlertPermission } from "./alertPermission";

/**
 * The phone's notification permission, which decides whether a phase-end alert can sound.
 * Rust owns the check and the request; this only mirrors the answer. It's read again whenever the
 * app comes back to the front, because the user may have changed it in Android's settings.
 * `error` holds a failed check or request, since both would otherwise leave the question open
 * with no sign of why.
 */
export function useAlertPermission() {
  const [permission, setPermission] = useState<AlertPermission | null>(null);
  const [dismissed, setDismissed] = useState(false);
  const [error, setError] = useState("");

  const settle = useCallback(
    (answer: Promise<AlertPermission>) =>
      answer.then(
        (p) => {
          setPermission(p);
          setError("");
        },
        (e) => setError(String(e)),
      ),
    [],
  );

  const refresh = useCallback(() => {
    settle(invoke<AlertPermission>("notification_permission"));
  }, [settle]);

  useEffect(() => {
    refresh();
    const onShow = () => document.visibilityState === "visible" && refresh();
    document.addEventListener("visibilitychange", onShow);
    return () => document.removeEventListener("visibilitychange", onShow);
  }, [refresh]);

  const request = () => settle(invoke<AlertPermission>("request_notification_permission"));
  return { permission, dismissed, error, request, dismiss: () => setDismissed(true) };
}
