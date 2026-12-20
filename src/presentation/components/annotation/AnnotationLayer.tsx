import type { AnnotationStoreHook } from '@/application/stores/useAnnotationStore';
import { isPassThroughTool } from '@/domain/annotation';
import type { Settings } from '@/domain/settings';
import { useAnnotationEngine } from '../../hooks/useAnnotationEngine';
import { cx } from '../cx';

interface AnnotationLayerProps {
  readonly store: AnnotationStoreHook;
  readonly annotation: Settings['annotation'];
  readonly className?: string;
}

/** Calque de dessin plein cadre : inerte en mode Souris, réticule sinon. */
export function AnnotationLayer({ store, annotation, className }: AnnotationLayerProps) {
  const canvasRef = useAnnotationEngine(store, annotation);
  const passive = isPassThroughTool(annotation.tool);
  return (
    <canvas
      ref={canvasRef}
      className={cx('absolute inset-0 w-full h-full touch-none', passive ? 'pointer-events-none' : 'cursor-crosshair', className)}
    />
  );
}
