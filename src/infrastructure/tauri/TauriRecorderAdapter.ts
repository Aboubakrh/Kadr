import type { IRecorderPort } from '@/application/ports';
import { call, subscribe } from './ipc';

export const tauriRecorder: IRecorderPort = {
  getState: () => call('get_recording_state'),
  start: (config) => call('start_recording', { config }),
  pause: () => call('pause_recording'),
  resume: () => call('resume_recording'),
  stop: () => call('stop_recording'),
  beginRegionSelection: async (monitorId) => {
    await call('begin_region_selection', { monitorId });
  },
  cancelRegionSelection: async () => {
    await call('cancel_region_selection');
  },
  onStateChange: (listener) => subscribe('kadr://recording', listener),
};
