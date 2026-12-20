import { useCallback } from 'react';
import { startRecording, stopRecording, type CaptureSelection } from '@/application/useCases';
import type { Settings } from '@/domain/settings';
import { ports, useRecordingStore } from '../../../composition';

/** Démarrer (ou ouvrir la sélection de zone) et arrêter depuis le Studio. */
export function useRecordingActions(settings: Settings | null, selection: CaptureSelection) {
  const start = useCallback(async () => {
    if (settings === null) return;
    await useRecordingStore.getState().run(() => startRecording(ports.recorder, settings, selection));
  }, [settings, selection]);

  const stop = useCallback(async () => {
    await useRecordingStore.getState().run(() => stopRecording(ports.recorder));
  }, []);

  return { start, stop };
}
