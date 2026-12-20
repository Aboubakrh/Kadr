import { describeVideoShort, type VideoMetadata } from '@/domain/recording';
import { cx, STATE_TRANSITION } from '../../../components/cx';
import { Icon } from '../../../components/ui';
import { ports } from '../../../composition';

interface RecordingCardProps {
  readonly video: VideoMetadata;
  readonly active: boolean;
  readonly onSelect: () => void;
}

export function RecordingCard({ video, active, onSelect }: RecordingCardProps) {
  return (
    <button
      type="button"
      aria-current={active}
      onClick={onSelect}
      className={cx(
        'w-full text-left p-gutter-md rounded-md border flex items-center gap-gutter-md',
        STATE_TRANSITION,
        active ? 'bg-surface-container border-on-surface' : 'bg-surface-container-lowest border-outline-variant hover:bg-surface',
      )}
    >
      <div className="w-24 aspect-video rounded-sm border border-outline-variant bg-surface shrink-0 overflow-hidden flex items-center justify-center" aria-hidden="true">
        {video.thumbnailPath !== null ? (
          <img src={`${ports.storage.mediaUrl(video.thumbnailPath)}?v=${video.sizeBytes}`} alt="" className="w-full h-full object-cover" />
        ) : (
          <Icon name="movie" className="text-on-surface-variant" />
        )}
      </div>
      <div className="flex flex-col gap-gutter-xs min-w-0">
        <span className="font-title text-title-sm text-on-surface truncate">{video.title}</span>
        <span className="font-body text-body-sm text-on-surface-variant tabular-nums">{describeVideoShort(video)}</span>
      </div>
    </button>
  );
}
