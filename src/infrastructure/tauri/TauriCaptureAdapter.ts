import type { ICapturePort } from '@/application/ports';
import { call, subscribe } from './ipc';

export const tauriCapture: ICapturePort = {
  listMonitors: () => call('list_monitors'),
  listWindows: () => call('list_windows'),
  capabilities: () => call('get_capabilities'),
  preview: (target) => call('capture_preview', { target }),
  watchSystemAudioLevel: async (listener) => {
    const unsubscribe = subscribe('kadr://system-audio-level', listener);
    await call('start_system_audio_meter');
    return () => {
      unsubscribe();
      void call('stop_system_audio_meter');
    };
  },
};
