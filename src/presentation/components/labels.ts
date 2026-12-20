import type { AnnotationColorId, AnnotationTool } from '@/domain/annotation';
import type { CaptureMode } from '@/domain/recording';
import type { CameraSize, EncoderId, Resolution, ShortcutAction } from '@/domain/settings';

/** Libellés d'interface (français), uniques pour toutes les fenêtres. */
export const COLOR_LABELS: Record<AnnotationColorId, string> = { black: 'Noir', red: 'Rouge', blue: 'Bleu', green: 'Vert' };

export const TOOL_LABELS: Record<AnnotationTool, string> = { cursor: 'Souris', brush: 'Pinceau', laser: 'Laser' };

export const TOOL_ICONS: Record<AnnotationTool, string> = { cursor: 'near_me', brush: 'brush', laser: 'adjust' };

export const CAPTURE_MODE_LABELS: Record<CaptureMode, string> = { screen: 'Écran entier', window: 'Fenêtre', region: 'Zone' };

export const CAMERA_SIZE_LABELS: Record<CameraSize, string> = { small: 'Petite', medium: 'Moyenne', large: 'Grande' };

export const RESOLUTION_LABELS: Record<Resolution, string> = { '1080p': '1080p', '1440p': '1440p', '2160p': '4K' };

export const ENCODER_LABELS: Record<EncoderId, string> = {
  h264_nvenc: 'NVIDIA NVENC',
  h264_qsv: 'Intel QSV',
  h264_vaapi: 'VA-API',
  h264_videotoolbox: 'VideoToolbox',
  libx264: 'x264',
};

export const SHORTCUT_LABELS: Record<ShortcutAction, string> = {
  toggleRecording: 'Enregistrer',
  brush: 'Pinceau',
  laser: 'Laser',
  cursor: 'Souris',
  clear: 'Effacer',
};

/** Wayland : la source est choisie dans la fenêtre de partage du système. */
export const SYSTEM_PICKER_LABEL = 'Choisie au démarrage';
