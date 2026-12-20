import { useEffect, useState } from 'react';
import { ports } from '../../../composition';

export type StudioTab = 'studio' | 'library' | 'settings';

/** Onglet actif ; bascule sur la Bibliothèque quand un enregistrement vient d'aboutir. */
export function useStudioNavigation() {
  const [tab, setTab] = useState<StudioTab>('studio');
  useEffect(
    () =>
      ports.storage.onLibraryChange((selected) => {
        if (selected !== null && document.visibilityState === 'hidden') setTab('library');
      }),
    [],
  );
  useEffect(
    () =>
      ports.recorder.onStateChange((state) => {
        if (state.status === 'idle') return;
        setTab((current) => (current === 'library' ? 'studio' : current));
      }),
    [],
  );
  return { tab, setTab };
}
