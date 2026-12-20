import { getCurrentWindow } from '@tauri-apps/api/window';
import type { IWindowControlPort } from '@/application/ports';
import { call, subscribe } from './ipc';

export const tauriWindowControl: IWindowControlPort = {
  getOverlayState: () => call('get_overlay_state'),
  onOverlayChange: (listener) => subscribe('kadr://overlay', listener),
  setInteractiveRegions: async (regions) => {
    await call('set_overlay_interactive_regions', { regions });
  },
  onShortcut: (listener) => subscribe('kadr://shortcut', listener),
  onFailure: (listener) => subscribe('kadr://failure', listener),
  startDragging: () => getCurrentWindow().startDragging(),
};
