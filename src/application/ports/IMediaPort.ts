import type { Unsubscribe } from './types';

export interface IMediaPort {
  readonly openCamera: () => Promise<MediaStream>;
  /** Mesure le niveau du micro (0..1) jusqu'à désinscription. */
  readonly watchMicrophoneLevel: (listener: (level: number) => void) => Promise<Unsubscribe>;
  readonly microphoneLabel: () => Promise<string | null>;
}
