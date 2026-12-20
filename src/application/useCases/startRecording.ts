import type { CaptureTarget, RecordingConfig, RecordingState } from '@/domain/recording';
import type { Settings } from '@/domain/settings';
import type { Rect } from '@/domain/shared/geometry';
import type { IRecorderPort } from '../ports';

/** Source choisie dans le Studio : écran courant et fenêtre éventuelle. */
export interface CaptureSelection {
  readonly monitorId: string | null;
  readonly windowId: string | null;
  /** La fenêtre est choisie dans le sélecteur du système (Wayland). */
  readonly systemPicker: boolean;
}

export class CaptureSelectionError extends Error {
  constructor(message: string) {
    super(message);
    this.name = 'CaptureSelectionError';
  }
}

function targetFor(settings: Settings, selection: CaptureSelection): CaptureTarget | 'select-region' {
  const { mode } = settings.capture;
  if (mode === 'window') {
    if (selection.systemPicker) return { kind: 'window', windowId: null };
    if (selection.windowId === null) throw new CaptureSelectionError('Choisissez une fenêtre à enregistrer');
    return { kind: 'window', windowId: selection.windowId };
  }
  if (selection.monitorId === null) throw new CaptureSelectionError('Aucun écran disponible');
  return mode === 'region' ? 'select-region' : { kind: 'screen', monitorId: selection.monitorId };
}

export function recordingConfig(settings: Settings, target: CaptureTarget): RecordingConfig {
  return { target, microphone: settings.audio.microphone, systemAudio: settings.audio.systemAudio };
}

/** Démarre directement, ou ouvre la sélection de zone sur l'écran choisi. */
export async function startRecording(
  recorder: IRecorderPort,
  settings: Settings,
  selection: CaptureSelection,
): Promise<RecordingState | null> {
  const target = targetFor(settings, selection);
  if (target === 'select-region') {
    if (selection.monitorId !== null) await recorder.beginRegionSelection(selection.monitorId);
    return null;
  }
  return recorder.start(recordingConfig(settings, target));
}

export function confirmRegion(
  recorder: IRecorderPort,
  settings: Settings,
  monitorId: string,
  area: Rect,
): Promise<RecordingState> {
  return recorder.start(recordingConfig(settings, { kind: 'region', monitorId, area }));
}
