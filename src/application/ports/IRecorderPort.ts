import type { RecordingConfig, RecordingState, VideoMetadata } from '@/domain/recording';
import type { Unsubscribe } from './types';

export interface IRecorderPort {
  readonly getState: () => Promise<RecordingState>;
  readonly start: (config: RecordingConfig) => Promise<RecordingState>;
  readonly pause: () => Promise<RecordingState>;
  readonly resume: () => Promise<RecordingState>;
  readonly stop: () => Promise<VideoMetadata>;
  readonly beginRegionSelection: (monitorId: string) => Promise<void>;
  readonly cancelRegionSelection: () => Promise<void>;
  readonly onStateChange: (listener: (state: RecordingState) => void) => Unsubscribe;
}
