import { useEffect } from 'react';
import type { TrimRange } from '@/application/ports';
import type { VideoMetadata } from '@/domain/recording';
import { ports } from '../../../composition';
import { PlaybackBar } from './PlaybackBar';
import { usePlayback } from './usePlayback';

interface VideoPlayerProps {
  readonly video: VideoMetadata;
  readonly trim: TrimRange | null;
  readonly onTrimChange: (range: TrimRange) => void;
}

/** Carte lecteur 16:9 et barre de lecture M3 (ou rail de découpe). */
export function VideoPlayer({ video, trim, onTrimChange }: VideoPlayerProps) {
  const source = `${ports.storage.mediaUrl(video.path)}?v=${video.sizeBytes}`;
  const playback = usePlayback(source, video.durationMs);
  const { seekMs } = playback;

  useEffect(() => {
    if (trim !== null) seekMs(trim.startMs);
  }, [trim, seekMs]);

  return (
    <div className="w-full max-w-[900px] mx-auto bg-surface-container-lowest rounded-lg border border-outline-variant overflow-hidden flex flex-col">
      <div className="aspect-video w-full bg-surface-container-lowest relative overflow-hidden border-b border-outline-variant">
        <video
          ref={playback.videoRef}
          key={source}
          src={source}
          preload="metadata"
          poster={video.thumbnailPath === null ? undefined : ports.storage.mediaUrl(video.thumbnailPath)}
          className="w-full h-full object-contain"
          onClick={playback.toggle}
        />
      </div>
      <PlaybackBar
        playing={playback.playing}
        positionMs={playback.positionMs}
        durationMs={playback.durationMs}
        trim={trim}
        onToggle={playback.toggle}
        onSeek={seekMs}
        onTrimChange={onTrimChange}
      />
    </div>
  );
}
