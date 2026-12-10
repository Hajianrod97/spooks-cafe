import type { Phase } from "./types";

export type AlertPermission = "granted" | "denied" | "prompt";

/** What to say about phase-end alerts: ask for the permission, or note that they're off. */
export type AlertNote = "ask" | "off" | null;

/**
 * The note only matters once a timer is running (the first Start focus is when it first shows).
 * "Not now" hides the question until the next launch, but a refusal keeps its reminder: the
 * alert really won't sound, and only Android's settings can change that.
 */
export function alertNote(permission: AlertPermission | null, phase: Phase, dismissed: boolean): AlertNote {
  if (phase === "idle") return null;
  if (permission === "prompt") return dismissed ? null : "ask";
  if (permission === "denied") return "off";
  return null;
}
