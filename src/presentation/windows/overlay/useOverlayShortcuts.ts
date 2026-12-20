import { useEffect } from 'react';
import { clearAnnotations, toggleAnnotationMode, undoStroke } from '@/application/useCases';
import type { AnnotationTool } from '@/domain/annotation';
import type { ShortcutAction } from '@/domain/settings';
import { ports, useSettingsStore } from '../../composition';
import { useOverlayAnnotations } from './overlayAnnotations';

const TOOL_FOR: Partial<Record<ShortcutAction, AnnotationTool>> = { brush: 'brush', laser: 'laser', cursor: 'cursor' };

/** Raccourcis globaux d'annotation et `Ctrl+Z` local pendant l'enregistrement. */
export function useOverlayShortcuts(active: boolean): void {
  useEffect(() => {
    if (!active) return undefined;
    const unsubscribe = ports.windows.onShortcut((action) => {
      const tool = TOOL_FOR[action];
      if (tool !== undefined) void toggleAnnotationMode(useSettingsStore.getState(), tool);
      else if (action === 'clear') clearAnnotations(useOverlayAnnotations.getState());
    });
    const onKeyDown = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.code === 'KeyZ') {
        event.preventDefault();
        undoStroke(useOverlayAnnotations.getState());
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => {
      unsubscribe();
      window.removeEventListener('keydown', onKeyDown);
    };
  }, [active]);
}
