import { create } from 'zustand';
import { canUndo, clearStrokes, commitStroke, EMPTY_HISTORY, undo, type Stroke, type StrokeHistory } from '@/domain/annotation';

export interface AnnotationStore {
  readonly history: StrokeHistory;
  readonly canUndo: boolean;
  readonly commit: (stroke: Stroke) => void;
  readonly undo: () => void;
  readonly clear: () => void;
}

const withHistory = (history: StrokeHistory) => ({ history, canUndo: canUndo(history) });

/** Tracés du pinceau, propres à chaque fenêtre de dessin. */
export function createAnnotationStore() {
  return create<AnnotationStore>()((set, get) => ({
    ...withHistory(EMPTY_HISTORY),
    commit: (stroke) => {
      set(withHistory(commitStroke(get().history, stroke)));
    },
    undo: () => {
      set(withHistory(undo(get().history)));
    },
    clear: () => {
      set(withHistory(clearStrokes(get().history)));
    },
  }));
}

export type AnnotationStoreHook = ReturnType<typeof createAnnotationStore>;
