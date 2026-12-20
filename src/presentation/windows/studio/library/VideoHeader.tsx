import { describeVideo, type VideoMetadata } from '@/domain/recording';
import { Button } from '../../../components/ui';
import { EditableTitle } from './EditableTitle';

interface VideoHeaderProps {
  readonly video: VideoMetadata;
  readonly trimming: boolean;
  readonly busy: boolean;
  readonly onRename: (title: string) => void;
  readonly onTrim: () => void;
  readonly onCancelTrim: () => void;
  readonly onApplyTrim: () => void;
  readonly onDelete: () => void;
  readonly onExport: () => void;
}

/** Titre, métadonnées et actions de la vidéo sélectionnée. */
export function VideoHeader(props: VideoHeaderProps) {
  const { video, trimming, busy } = props;
  return (
    <div className="w-full max-w-[900px] mx-auto flex items-center justify-between gap-gutter-lg">
      <div className="flex flex-col gap-gutter-xs min-w-0">
        <EditableTitle title={video.title} onCommit={props.onRename} />
        <p className="font-body text-body-sm text-on-surface-variant tabular-nums">{describeVideo(video)}</p>
      </div>
      <div className="flex items-center gap-gutter-sm shrink-0">
        {trimming ? (
          <>
            <Button disabled={busy} onClick={props.onCancelTrim}>Annuler</Button>
            <Button variant="inverse" className="px-gutter-xl" disabled={busy} onClick={props.onApplyTrim}>
              Appliquer
            </Button>
          </>
        ) : (
          <>
            <Button disabled={busy} onClick={props.onTrim}>Couper</Button>
            <Button disabled={busy} onClick={props.onDelete}>Supprimer</Button>
            <Button variant="inverse" className="px-gutter-xl" disabled={busy} onClick={props.onExport}>
              Exporter
            </Button>
          </>
        )}
      </div>
    </div>
  );
}
