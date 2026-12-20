import type { Rect } from '../shared/geometry';

export type CaptureMode = 'screen' | 'window' | 'region';

/**
 * Accès à l'image de l'écran : direct, ou par le portail du système (Wayland),
 * qui fait choisir l'écran ou la fenêtre au démarrage de l'enregistrement.
 */
export type CaptureBackend = 'direct' | 'portal';

export const CAPTURE_MODES: readonly CaptureMode[] = ['screen', 'window', 'region'];

export interface MonitorInfo {
  readonly id: string;
  readonly name: string;
  readonly bounds: Rect;
  readonly scaleFactor: number;
}

export interface WindowInfo {
  readonly id: string;
  readonly title: string;
  readonly bounds: Rect;
}

export type CaptureTarget =
  | { readonly kind: 'screen'; readonly monitorId: string }
  /** `null` : fenêtre choisie dans le sélecteur du système. */
  | { readonly kind: 'window'; readonly windowId: string | null }
  | { readonly kind: 'region'; readonly monitorId: string; readonly area: Rect };

export interface RecordingConfig {
  readonly target: CaptureTarget;
  readonly microphone: boolean;
  readonly systemAudio: boolean;
}

/** Une zone trop petite est refusée : FFmpeg exige au moins 2×2 px en dimensions paires. */
export const MIN_REGION_SIZE = 64;

export function isUsableRegion(area: Rect): boolean {
  return area.width >= MIN_REGION_SIZE && area.height >= MIN_REGION_SIZE;
}
