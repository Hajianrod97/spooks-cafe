import { alertNote } from "./alertPermission";
import type { Phase } from "./types";
import { useAlertPermission } from "./useAlertPermission";

/** Phone only: explains why alerts need a permission, or that they're off without it. */
export function AlertNote({ phase }: { phase: Phase }) {
  const { permission, dismissed, declined, error, request, dismiss } = useAlertPermission();
  const note = alertNote(permission, phase, dismissed, declined);

  return (
    <>
      {note === "ask" && (
        <div className="alert-note">
          <p>Spook can ping you when focus ends, even with the screen off.</p>
          <div className="alert-note-buttons">
            <button type="button" onClick={request}>
              Allow
            </button>
            <button type="button" onClick={dismiss}>
              Not now
            </button>
          </div>
        </div>
      )}
      {note === "off" && <p className="alert-note">Alerts are off · turn them on in Android settings</p>}
      {error && <p className="error">{error}</p>}
    </>
  );
}
