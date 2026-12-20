import type { CSSProperties } from 'react';
import { ANNOTATION_COLOR_ORDER, ANNOTATION_COLORS, type AnnotationColorId } from '@/domain/annotation';
import { cx } from '../cx';
import { COLOR_LABELS } from '../labels';

interface ColorSwatchesProps {
  readonly value: AnnotationColorId;
  readonly onChange: (color: AnnotationColorId) => void;
  /** `dock` : pastilles 16 px, anneau de la couleur ; `popover` : 20 px, anneau sombre. */
  readonly variant: 'dock' | 'popover';
}

export function ColorSwatches({ value, onChange, variant }: ColorSwatchesProps) {
  const dock = variant === 'dock';
  return (
    <div role="radiogroup" aria-label="Couleurs" className={cx('flex items-center', dock ? 'gap-gutter-sm pl-gutter-xs' : 'gap-gutter-md pt-gutter-xs')}>
      {ANNOTATION_COLOR_ORDER.map((color) => {
        const selected = color === value;
        const hex = ANNOTATION_COLORS[color];
        return (
          <button
            key={color}
            type="button"
            role="radio"
            aria-checked={selected}
            aria-label={COLOR_LABELS[color]}
            onClick={() => {
              onChange(color);
            }}
            className={cx('rounded-full transition-transform duration-state-change', dock ? 'w-4 h-4' : 'w-5 h-5', selected && 'ring-2 ring-offset-2')}
            style={{ backgroundColor: hex, '--tw-ring-color': dock ? hex : ANNOTATION_COLORS.black } as CSSProperties}
          />
        );
      })}
    </div>
  );
}
