import type { VideoMetadata } from '@/domain/recording';
import type { IStoragePort, TrimRange } from '../ports';

const FORBIDDEN = /[\\/:*?"<>|]+/g;

export function exportFileName(video: Pick<VideoMetadata, 'title'>): string {
  const base = video.title.replace(FORBIDDEN, '-').trim();
  return `${base.length > 0 ? base : 'Kadr'}.mp4`;
}

/** Exporte une copie à l'emplacement choisi ; `false` si l'utilisateur annule. */
export async function exportVideo(storage: IStoragePort, video: VideoMetadata): Promise<boolean> {
  const destination = await storage.pickExportPath(exportFileName(video));
  if (destination === null) return false;
  await storage.exportVideo(video.id, destination);
  return true;
}

export function trimVideo(storage: IStoragePort, video: VideoMetadata, range: TrimRange): Promise<VideoMetadata> {
  return storage.trimVideo(video.id, {
    startMs: Math.round(Math.max(0, range.startMs)),
    endMs: Math.round(Math.min(video.durationMs, range.endMs)),
  });
}

export function deleteVideo(storage: IStoragePort, video: VideoMetadata): Promise<void> {
  return storage.deleteVideo(video.id);
}

export function renameVideo(storage: IStoragePort, video: VideoMetadata, title: string): Promise<VideoMetadata> | null {
  const clean = title.trim();
  return clean.length === 0 || clean === video.title ? null : storage.renameVideo(video.id, clean);
}
