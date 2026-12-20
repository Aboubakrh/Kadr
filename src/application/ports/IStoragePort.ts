import type { VideoMetadata } from '@/domain/recording';
import type { Settings } from '@/domain/settings';
import type { Unsubscribe } from './types';

export interface TrimRange {
  readonly startMs: number;
  readonly endMs: number;
}

export interface IStoragePort {
  readonly getSettings: () => Promise<Settings>;
  readonly updateSettings: (settings: Settings) => Promise<Settings>;
  readonly onSettingsChange: (listener: (settings: Settings) => void) => Unsubscribe;
  readonly listVideos: () => Promise<VideoMetadata[]>;
  readonly renameVideo: (id: string, title: string) => Promise<VideoMetadata>;
  readonly deleteVideo: (id: string) => Promise<void>;
  readonly trimVideo: (id: string, range: TrimRange) => Promise<VideoMetadata>;
  readonly exportVideo: (id: string, destination: string) => Promise<void>;
  readonly onLibraryChange: (listener: (selected: string | null) => void) => Unsubscribe;
  readonly pickDirectory: (current: string) => Promise<string | null>;
  readonly pickExportPath: (suggestedName: string) => Promise<string | null>;
  /** URL lisible par `<video>`/`<img>` pour un fichier local. */
  readonly mediaUrl: (path: string) => string;
}
