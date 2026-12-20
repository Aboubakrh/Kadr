import type { Stroke } from './stroke';

export interface StrokeHistory {
  readonly present: readonly Stroke[];
  readonly past: readonly (readonly Stroke[])[];
}

export const HISTORY_LIMIT = 100;

export const EMPTY_HISTORY: StrokeHistory = { present: [], past: [] };

function snapshot(history: StrokeHistory, next: readonly Stroke[]): StrokeHistory {
  const past = [...history.past, history.present].slice(-HISTORY_LIMIT);
  return { present: next, past };
}

export function commitStroke(history: StrokeHistory, stroke: Stroke): StrokeHistory {
  return snapshot(history, [...history.present, stroke]);
}

/** L'effacement complet est lui-même annulable. */
export function clearStrokes(history: StrokeHistory): StrokeHistory {
  if (history.present.length === 0) return history;
  return snapshot(history, []);
}

export function undo(history: StrokeHistory): StrokeHistory {
  const previous = history.past[history.past.length - 1];
  if (previous === undefined) return history;
  return { present: previous, past: history.past.slice(0, -1) };
}

export function canUndo(history: StrokeHistory): boolean {
  return history.past.length > 0;
}
