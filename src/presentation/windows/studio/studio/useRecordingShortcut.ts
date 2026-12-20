import { useEffect } from 'react';
import type { CaptureSelection } from '@/application/useCases';
import type { Settings } from '@/domain/settings';
import { ports, useRecordingStore } from '../../../composition';
import { useRecordingActions } from './useRecordingActions';

/** Raccourci global « Enregistrer » : démarre, annule la sélection de zone ou arrête. */
export function useRecordingShortcut(settings: Settings | null, selection: CaptureSelection): void {
  const { start, stop } = useRecordingActions(settings, selection);
  useEffect(
    () =>
      ports.windows.onShortcut((action) => {
        if (action !== 'toggleRecording') return;
        const { state, overlay, busy } = useRecordingStore.getState();
        if (busy) return;
        if (overlay.phase === 'selecting') void ports.recorder.cancelRegionSelection();
        else if (state.status === 'idle') void start();
        else void stop();
      }),
    [start, stop],
  );
}
