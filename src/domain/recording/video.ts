import { formatDuration, formatFileSize, formatResolution } from './format';

export interface VideoMetadata {
  readonly id: string;
  readonly title: string;
  readonly path: string;
  readonly thumbnailPath: string | null;
  readonly createdAt: string;
  readonly durationMs: number;
  readonly width: number;
  readonly height: number;
  readonly fps: number;
  readonly sizeBytes: number;
}

export function describeVideo(video: VideoMetadata): string {
  return [
    formatDuration(video.durationMs),
    formatResolution(video.height),
    `${video.fps} fps`,
    formatFileSize(video.sizeBytes),
  ].join(' · ');
}

export function describeVideoShort(video: VideoMetadata): string {
  return `${formatDuration(video.durationMs)} · ${formatFileSize(video.sizeBytes)}`;
}

export function matchesQuery(video: VideoMetadata, query: string): boolean {
  const needle = query.trim().toLocaleLowerCase('fr');
  return needle.length === 0 || video.title.toLocaleLowerCase('fr').includes(needle);
}

export function sortByNewest(videos: readonly VideoMetadata[]): VideoMetadata[] {
  return [...videos].sort((a, b) => b.createdAt.localeCompare(a.createdAt));
}
