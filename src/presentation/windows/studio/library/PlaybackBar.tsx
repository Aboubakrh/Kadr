import type { TrimRange } from '@/application/ports';
import { formatDuration } from '@/domain/recording';
import { IconButton, Slider } from '../../../components/ui';
import { TrimRail } from './TrimRail';

interface PlaybackBarProps {
  readonly playing: boolean;
  readonly positionMs: number;
  readonly durationMs: number;
  readonly trim: TrimRange | null;
  readonly onToggle: () => void;
  readonly onSeek: (ms: number) => void;
  readonly onTrimChange: (range: TrimRange) => void;
}

export function PlaybackBar({ playing, positionMs, durationMs, trim, onToggle, onSeek, onTrimChange }: PlaybackBarProps) {
  const time = trim === null ? `${formatDuration(positionMs)} / ${formatDuration(durationMs)}` : `${formatDuration(trim.startMs)} – ${formatDuration(trim.endMs)}`;
  return (
    <div className="h-14 px-gutter-xl bg-surface-container-lowest flex items-center gap-gutter-lg">
      <IconButton icon={playing ? 'pause' : 'play_arrow'} label={playing ? 'Pause' : 'Lecture'} variant="plain" onClick={onToggle} />
      {trim === null ? (
        <Slider
          label="Progression"
          thumb="sm"
          min={0}
          max={Math.max(1, Math.round(durationMs))}
          step={100}
          value={Math.round(positionMs)}
          valueText={formatDuration(positionMs)}
          onChange={onSeek}
        />
      ) : (
        <TrimRail range={trim} durationMs={durationMs} positionMs={positionMs} onChange={onTrimChange} />
      )}
      <span className="font-label text-label-md text-on-surface-variant tabular-nums shrink-0">{time}</span>
    </div>
  );
}
