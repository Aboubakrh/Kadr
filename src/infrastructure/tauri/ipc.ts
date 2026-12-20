import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { Capabilities, OverlayState, TrimRange, Unsubscribe } from '@/application/ports';
import type { CaptureTarget, MonitorInfo, RecordingConfig, RecordingState, VideoMetadata, WindowInfo } from '@/domain/recording';
import type { Settings, ShortcutAction } from '@/domain/settings';
import type { Rect } from '@/domain/shared/geometry';

/** Contrat IPC unique : nom de commande → arguments et résultat (miroir de `commands/`). */
interface Commands {
  get_recording_state: [Record<string, never>, RecordingState];
  start_recording: [{ config: RecordingConfig }, RecordingState];
  pause_recording: [Record<string, never>, RecordingState];
  resume_recording: [Record<string, never>, RecordingState];
  stop_recording: [Record<string, never>, VideoMetadata];
  begin_region_selection: [{ monitorId: string }, null];
  cancel_region_selection: [Record<string, never>, null];
  get_overlay_state: [Record<string, never>, OverlayState];
  set_overlay_interactive_regions: [{ regions: readonly Rect[] }, null];
  list_videos: [Record<string, never>, VideoMetadata[]];
  rename_video: [{ id: string; title: string }, VideoMetadata];
  delete_video: [{ id: string }, null];
  trim_video: [{ id: string; range: TrimRange }, VideoMetadata];
  export_video: [{ id: string; destination: string }, null];
  get_settings: [Record<string, never>, Settings];
  update_settings: [{ settings: Settings }, Settings];
  list_monitors: [Record<string, never>, MonitorInfo[]];
  list_windows: [Record<string, never>, WindowInfo[]];
  get_capabilities: [Record<string, never>, Capabilities];
  capture_preview: [{ target: CaptureTarget }, string];
  start_system_audio_meter: [Record<string, never>, null];
  stop_system_audio_meter: [Record<string, never>, null];
}

/** Évènements émis par `infrastructure/tauri_events.rs`. */
interface Events {
  'kadr://recording': RecordingState;
  'kadr://settings': Settings;
  'kadr://library': { selected: string | null };
  'kadr://overlay': OverlayState;
  'kadr://shortcut': ShortcutAction;
  'kadr://system-audio-level': number;
  'kadr://failure': string;
}

export function call<K extends keyof Commands>(
  command: K,
  ...args: Commands[K][0] extends Record<string, never> ? [] : [Commands[K][0]]
): Promise<Commands[K][1]> {
  return invoke<Commands[K][1]>(command, args[0]);
}

/** Abonnement synchrone : la désinscription fonctionne même avant la résolution de `listen`. */
export function subscribe<E extends keyof Events>(event: E, listener: (payload: Events[E]) => void): Unsubscribe {
  let active = true;
  const pending = listen<Events[E]>(event, ({ payload }) => {
    if (active) listener(payload);
  });
  return () => {
    active = false;
    void pending.then((unlisten) => {
      unlisten();
    });
  };
}
