import { create } from 'zustand';
import { patchSettings, type Settings, type SettingsSection } from '@/domain/settings';
import type { Capabilities, ICapturePort, IStoragePort } from '../ports';

export interface SettingsStore {
  readonly settings: Settings | null;
  readonly capabilities: Capabilities;
  readonly error: string | null;
  readonly load: () => Promise<void>;
  readonly update: <K extends SettingsSection>(section: K, patch: Partial<Settings[K]>) => Promise<void>;
  readonly clearError: () => void;
}

const message = (error: unknown): string => (error instanceof Error ? error.message : String(error));

/** Réglages partagés : persistés côté Rust, synchronisés entre fenêtres par évènement. */
export function createSettingsStore(storage: IStoragePort, capture: ICapturePort) {
  const store = create<SettingsStore>()((set, get) => ({
    settings: null,
    capabilities: { encoders: [], systemAudio: false, captureBackend: 'direct' },
    error: null,
    load: async () => {
      const [settings, capabilities] = await Promise.all([storage.getSettings(), capture.capabilities()]);
      set({ settings, capabilities });
    },
    update: async (section, patch) => {
      const current = get().settings;
      if (current === null) return;
      const next = patchSettings(current, section, patch);
      set({ settings: next, error: null });
      try {
        set({ settings: await storage.updateSettings(next) });
      } catch (error) {
        set({ settings: current, error: message(error) });
      }
    },
    clearError: () => {
      set({ error: null });
    },
  }));
  storage.onSettingsChange((settings) => {
    store.setState({ settings });
  });
  return store;
}

export type SettingsStoreHook = ReturnType<typeof createSettingsStore>;
