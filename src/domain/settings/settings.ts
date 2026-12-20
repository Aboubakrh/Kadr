import type { AnnotationColorId } from '../annotation/palette';
import type { AnnotationTool } from '../annotation/tool';
import { DEFAULT_BRUSH_WIDTH } from '../annotation/tool';
import { DEFAULT_LASER_LIFETIME_MS } from '../annotation/laser';
import type { CaptureMode } from '../recording/config';
import type { Point } from '../shared/geometry';
import { DEFAULT_SHORTCUTS, type ShortcutMap } from './shortcuts';

export type Resolution = '1080p' | '1440p' | '2160p';
export const RESOLUTIONS: readonly Resolution[] = ['1080p', '1440p', '2160p'];
export const RESOLUTION_HEIGHT: Readonly<Record<Resolution, number>> = { '1080p': 1080, '1440p': 1440, '2160p': 2160 };

export type FrameRate = 30 | 60;
export const FRAME_RATES: readonly FrameRate[] = [30, 60];

export type EncoderId = 'h264_nvenc' | 'h264_qsv' | 'h264_vaapi' | 'h264_videotoolbox' | 'libx264';
export type EncoderPreference = 'auto' | EncoderId;

export type CameraShape = 'circle' | 'square';
export type CameraSize = 'small' | 'medium' | 'large';
export const CAMERA_SIZES: readonly CameraSize[] = ['small', 'medium', 'large'];
export const CAMERA_SIZE_PX: Readonly<Record<CameraSize, number>> = { small: 120, medium: 160, large: 200 };

export interface Settings {
  readonly shortcuts: ShortcutMap;
  readonly video: { readonly resolution: Resolution; readonly frameRate: FrameRate; readonly encoder: EncoderPreference };
  readonly storage: { readonly directory: string };
  readonly capture: { readonly mode: CaptureMode; readonly monitorId: string | null };
  readonly audio: { readonly microphone: boolean; readonly systemAudio: boolean };
  readonly camera: {
    readonly enabled: boolean;
    readonly shape: CameraShape;
    readonly size: CameraSize;
    /** Position normalisée (0..1) de la bulle dans la zone capturée. */
    readonly anchor: Point;
  };
  readonly annotation: {
    readonly tool: AnnotationTool;
    readonly color: AnnotationColorId;
    readonly brushWidth: number;
    readonly laserLifetimeMs: number;
  };
}

export const DEFAULT_SETTINGS: Settings = {
  shortcuts: DEFAULT_SHORTCUTS,
  video: { resolution: '1080p', frameRate: 60, encoder: 'auto' },
  storage: { directory: '' },
  capture: { mode: 'screen', monitorId: null },
  audio: { microphone: true, systemAudio: true },
  camera: { enabled: true, shape: 'circle', size: 'medium', anchor: { x: 0, y: 1 } },
  annotation: { tool: 'cursor', color: 'blue', brushWidth: DEFAULT_BRUSH_WIDTH, laserLifetimeMs: DEFAULT_LASER_LIFETIME_MS },
};

export type SettingsSection = keyof Settings;

/** Applique un correctif partiel sur une section, sans muter l'original. */
export function patchSettings<K extends SettingsSection>(
  settings: Settings,
  section: K,
  patch: Partial<Settings[K]>,
): Settings {
  return { ...settings, [section]: { ...settings[section], ...patch } };
}
