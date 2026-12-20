import { createRecordingStore } from '@/application/stores/useRecordingStore';
import { createSettingsStore } from '@/application/stores/useSettingsStore';
import { tauriCapture } from '@/infrastructure/tauri/TauriCaptureAdapter';
import { tauriRecorder } from '@/infrastructure/tauri/TauriRecorderAdapter';
import { tauriStorage } from '@/infrastructure/tauri/TauriStorageAdapter';
import { tauriWindowControl } from '@/infrastructure/tauri/TauriWindowControlAdapter';
import { browserMedia } from '@/infrastructure/media/BrowserMediaAdapter';

/** Racine de composition : seul endroit où l'interface connaît les adaptateurs concrets. */
export const ports = {
  recorder: tauriRecorder,
  windows: tauriWindowControl,
  storage: tauriStorage,
  capture: tauriCapture,
  media: browserMedia,
} as const;

export const useSettingsStore = createSettingsStore(ports.storage, ports.capture);
export const useRecordingStore = createRecordingStore(ports.recorder, ports.windows);
