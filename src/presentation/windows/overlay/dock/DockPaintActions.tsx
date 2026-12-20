import { clearAnnotations, undoStroke } from '@/application/useCases';
import type { AnnotationColorId } from '@/domain/annotation';
import { ColorSwatches, IconButton } from '../../../components/ui';
import { useSettingsStore } from '../../../composition';
import { useOverlayAnnotations } from '../overlayAnnotations';

/** Couleurs du pinceau, annulation et effacement. */
export function DockPaintActions({ color }: { color: AnnotationColorId }) {
  const canUndo = useOverlayAnnotations((s) => s.canUndo);
  return (
    <div className="flex items-center gap-gutter-md pr-gutter-xs">
      <ColorSwatches
        variant="dock"
        value={color}
        onChange={(next) => void useSettingsStore.getState().update('annotation', { color: next, tool: 'brush' })}
      />
      <div className="flex items-center gap-gutter-xs">
        <IconButton icon="undo" label="Annuler" disabled={!canUndo} onClick={() => { undoStroke(useOverlayAnnotations.getState()); }} />
        <IconButton icon="delete_outline" label="Effacer" onClick={() => { clearAnnotations(useOverlayAnnotations.getState()); }} />
      </div>
    </div>
  );
}
