import { Button } from '../../../../components/ui';
import { cx } from '../../../../components/cx';

interface RecordButtonProps {
  readonly recording: boolean;
  readonly busy: boolean;
  readonly onStart: () => void;
  readonly onStop: () => void;
}

/** Action principale : pastille ronde « Enregistrer », carrée « Arrêter ». */
export function RecordButton({ recording, busy, onStart, onStop }: RecordButtonProps) {
  return (
    <Button
      variant="primary"
      size="lg"
      disabled={busy}
      onClick={recording ? onStop : onStart}
      className="w-full focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"
    >
      <span aria-hidden="true" className={cx('w-3 h-3 bg-on-primary inline-block shrink-0', recording ? 'rounded-[2px]' : 'rounded-full')} />
      <span>{recording ? 'Arrêter' : 'Enregistrer'}</span>
    </Button>
  );
}
