import { stopRecording, togglePause } from '@/application/useCases';
import { elapsedMs, formatDuration } from '@/domain/recording';
import { Button, Icon } from '../../../components/ui';
import { cx } from '../../../components/cx';
import { ports, useRecordingStore } from '../../../composition';
import { useNow } from '../../../hooks/useNow';

/** Témoin, chronomètre, Pause/Reprendre et Arrêter. */
export function DockRecordingControls() {
  const state = useRecordingStore((s) => s.state);
  const busy = useRecordingStore((s) => s.busy);
  const paused = state.status === 'paused';
  const now = useNow(250, state.status === 'recording');
  const run = useRecordingStore.getState().run;
  return (
    <div className="flex items-center gap-gutter-sm pl-gutter-sm">
      <div className="flex items-center gap-gutter-sm pr-gutter-xs">
        <span aria-hidden="true" className={cx('w-2.5 h-2.5 rounded-full bg-primary shrink-0', paused ? 'opacity-40' : 'animate-pulse')} />
        <span className="font-label text-label-lg text-on-surface tabular-nums">{formatDuration(elapsedMs(state, now))}</span>
      </div>
      <Button
        variant="ghost"
        size="sm"
        className="gap-1.5 px-gutter-md"
        disabled={busy}
        onClick={() => void run(() => togglePause(ports.recorder, state))}
      >
        <Icon name={paused ? 'play_arrow' : 'pause'} />
        <span>{paused ? 'Reprendre' : 'Pause'}</span>
      </Button>
      <Button variant="primary" size="sm" className="gap-1.5" disabled={busy} onClick={() => void run(() => stopRecording(ports.recorder))}>
        <span aria-hidden="true" className="w-2.5 h-2.5 rounded-sm bg-on-primary inline-block shrink-0" />
        <span>Arrêter</span>
      </Button>
    </div>
  );
}
