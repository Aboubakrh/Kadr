import { convertFileSrc } from '@tauri-apps/api/core';
import { open, save } from '@tauri-apps/plugin-dialog';
import type { IStoragePort } from '@/application/ports';
import { call, subscribe } from './ipc';

export const tauriStorage: IStoragePort = {
  getSettings: () => call('get_settings'),
  updateSettings: (settings) => call('update_settings', { settings }),
  onSettingsChange: (listener) => subscribe('kadr://settings', listener),
  listVideos: () => call('list_videos'),
  renameVideo: (id, title) => call('rename_video', { id, title }),
  deleteVideo: async (id) => {
    await call('delete_video', { id });
  },
  trimVideo: (id, range) => call('trim_video', { id, range }),
  exportVideo: async (id, destination) => {
    await call('export_video', { id, destination });
  },
  onLibraryChange: (listener) => subscribe('kadr://library', ({ selected }) => {
    listener(selected);
  }),
  pickDirectory: async (current) => {
    const picked = await open({ directory: true, multiple: false, defaultPath: current });
    return typeof picked === 'string' ? picked : null;
  },
  pickExportPath: (suggestedName) =>
    save({ defaultPath: suggestedName, filters: [{ name: 'Vidéo MP4', extensions: ['mp4'] }] }),
  mediaUrl: (path) => convertFileSrc(path),
};
