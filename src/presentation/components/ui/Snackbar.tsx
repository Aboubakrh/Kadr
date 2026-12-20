import { useEffect } from 'react';
import { IconButton } from './IconButton';

interface SnackbarProps {
  readonly message: string | null;
  readonly onDismiss: () => void;
}

const AUTO_HIDE_MS = 6000;

/** Message d'erreur M3, en bas au centre, masqué automatiquement. */
export function Snackbar({ message, onDismiss }: SnackbarProps) {
  useEffect(() => {
    if (message === null) return undefined;
    const id = window.setTimeout(onDismiss, AUTO_HIDE_MS);
    return () => {
      window.clearTimeout(id);
    };
  }, [message, onDismiss]);
  if (message === null) return null;
  return (
    <div role="alert" className="fixed bottom-6 left-1/2 -translate-x-1/2 z-50 max-w-[560px] min-h-12 pl-gutter-lg pr-gutter-xs rounded-md bg-on-surface text-surface-container-lowest shadow-popover flex items-center gap-gutter-md">
      <span className="font-body text-body-md py-gutter-md">{message}</span>
      <IconButton icon="close" label="Fermer" className="text-surface-container-lowest hover:bg-on-surface-variant" variant="plain" onClick={onDismiss} />
    </div>
  );
}
