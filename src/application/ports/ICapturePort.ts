import type { CaptureBackend, CaptureTarget, MonitorInfo, WindowInfo } from '@/domain/recording';
import type { EncoderId } from '@/domain/settings';
import type { Unsubscribe } from './types';

export interface Capabilities {
  readonly encoders: readonly EncoderId[];
  readonly systemAudio: boolean;
  readonly captureBackend: CaptureBackend;
}

export interface ICapturePort {
  readonly listMonitors: () => Promise<MonitorInfo[]>;
  readonly listWindows: () => Promise<WindowInfo[]>;
  readonly capabilities: () => Promise<Capabilities>;
  /** Image de la cible sous forme d'URL de données JPEG. */
  readonly preview: (target: CaptureTarget) => Promise<string>;
  readonly watchSystemAudioLevel: (listener: (level: number) => void) => Promise<Unsubscribe>;
}
