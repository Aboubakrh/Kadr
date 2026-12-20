import { useEffect, useState } from 'react';
import { acceleratorFromChord, findConflict, type ShortcutAction, type ShortcutMap } from '@/domain/settings';
import { SHORTCUT_LABELS } from '../../../components/labels';
import { useSettingsStore } from '../../../composition';

/** Écoute la prochaine combinaison clavier pour réaffecter un raccourci. */
export function useShortcutCapture(shortcuts: ShortcutMap) {
  const [listening, setListening] = useState<ShortcutAction | null>(null);
  const [conflict, setConflict] = useState<string | null>(null);

  useEffect(() => {
    if (listening === null) return undefined;
    const onKeyDown = (event: KeyboardEvent) => {
      event.preventDefault();
      const accelerator = acceleratorFromChord(event);
      if (accelerator === null) return;
      const clash = findConflict(shortcuts, listening, accelerator);
      if (clash !== null) {
        setConflict(`Déjà utilisé par « ${SHORTCUT_LABELS[clash]} »`);
        return;
      }
      setConflict(null);
      setListening(null);
      void useSettingsStore.getState().update('shortcuts', { [listening]: accelerator });
    };
    const cancel = () => {
      setListening(null);
      setConflict(null);
    };
    window.addEventListener('keydown', onKeyDown);
    window.addEventListener('blur', cancel);
    return () => {
      window.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('blur', cancel);
    };
  }, [listening, shortcuts]);

  const toggle = (action: ShortcutAction) => {
    setConflict(null);
    setListening((current) => (current === action ? null : action));
  };

  return { listening, conflict, toggle };
}
