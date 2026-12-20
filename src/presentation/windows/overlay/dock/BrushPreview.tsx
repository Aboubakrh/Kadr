import { ANNOTATION_COLORS, type AnnotationColorId } from '@/domain/annotation';

/** Carré d'aperçu 24 px : pastille à l'épaisseur et à la couleur du pinceau. */
export function BrushPreview({ color, width }: { color: AnnotationColorId; width: number }) {
  return (
    <div className="w-6 h-6 rounded-sm bg-surface border border-outline-variant flex items-center justify-center shrink-0" aria-hidden="true">
      <span className="rounded-full" style={{ width, height: width, backgroundColor: ANNOTATION_COLORS[color] }} />
    </div>
  );
}
