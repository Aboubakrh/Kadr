import type { RecordingState, VideoMetadata } from '@/domain/recording';
import type { IRecorderPort } from '../ports';

export function togglePause(recorder: IRecorderPort, state: RecordingState): Promise<RecordingState> {
  return state.status === 'paused' ? recorder.resume() : recorder.pause();
}

export function stopRecording(recorder: IRecorderPort): Promise<VideoMetadata> {
  return recorder.stop();
}
