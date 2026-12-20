import { create } from 'zustand';
import { IDLE_RECORDING, type RecordingState } from '@/domain/recording';
import type { IRecorderPort, IWindowControlPort, OverlayState } from '../ports';

export interface RecordingStore {
  readonly state: RecordingState;
  readonly overlay: OverlayState;
  readonly busy: boolean;
  readonly error: string | null;
  readonly run: <T>(operation: () => Promise<T>) => Promise<T | null>;
  readonly clearError: () => void;
}

const HIDDEN_OVERLAY: OverlayState = { phase: 'hidden', tool: 'cursor', monitor: null };

/** État d'enregistrement miroir du service Rust, partagé par toutes les fenêtres. */
export function createRecordingStore(recorder: IRecorderPort, windows: IWindowControlPort) {
  const store = create<RecordingStore>()((set) => ({
    state: IDLE_RECORDING,
    overlay: HIDDEN_OVERLAY,
    busy: false,
    error: null,
    run: async (operation) => {
      set({ busy: true, error: null });
      try {
        return await operation();
      } catch (error) {
        set({ error: error instanceof Error ? error.message : String(error) });
        return null;
      } finally {
        set({ busy: false });
      }
    },
    clearError: () => {
      set({ error: null });
    },
  }));
  recorder.onStateChange((state) => {
    store.setState({ state });
  });
  windows.onOverlayChange((overlay) => {
    store.setState({ overlay });
  });
  windows.onFailure((error) => {
    store.setState({ error });
  });
  void Promise.all([recorder.getState(), windows.getOverlayState()]).then(([state, overlay]) => {
    store.setState({ state, overlay });
  });
  return store;
}

export type RecordingStoreHook = ReturnType<typeof createRecordingStore>;
