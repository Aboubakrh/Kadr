import type { KeyboardEvent } from 'react';
import { clamp } from '@/domain/shared/geometry';
import { useRailDrag } from '../../hooks/useRailDrag';
import { cx } from '../cx';

interface SliderProps {
  readonly value: number;
  readonly min: number;
  readonly max: number;
  readonly step?: number;
  readonly onChange: (value: number) => void;
  readonly label: string;
  readonly thumb?: 'sm' | 'md';
  readonly valueText?: string;
}

/** Rail plat de 4 px avec remplissage et curseur rond (lecteur, pinceau). */
export function Slider({ value, min, max, step = 1, onChange, label, thumb = 'md', valueText }: SliderProps) {
  const span = max - min;
  const fraction = span > 0 ? clamp((value - min) / span, 0, 1) : 0;
  const snap = (raw: number) => clamp(Math.round(raw / step) * step, min, max);
  const { ref, handlers } = useRailDrag((f) => {
    onChange(snap(min + f * span));
  });
  const onKeyDown = (event: KeyboardEvent) => {
    const delta = event.key === 'ArrowRight' || event.key === 'ArrowUp' ? step : event.key === 'ArrowLeft' || event.key === 'ArrowDown' ? -step : 0;
    if (delta !== 0) {
      event.preventDefault();
      onChange(snap(value + delta));
    }
  };
  const percent = `${fraction * 100}%`;
  return (
    <div
      ref={ref}
      role="slider"
      tabIndex={0}
      aria-label={label}
      aria-valuemin={min}
      aria-valuemax={max}
      aria-valuenow={value}
      aria-valuetext={valueText}
      onKeyDown={onKeyDown}
      className="flex-1 h-5 flex items-center cursor-pointer relative outline-none"
      {...handlers}
    >
      <div className="w-full h-1 rounded-full bg-outline-variant relative">
        <div className="h-1 rounded-full bg-on-surface" style={{ width: percent }} />
      </div>
      <div
        className={cx('rounded-full bg-on-surface absolute -translate-x-1/2', thumb === 'sm' ? 'w-3 h-3' : 'w-4 h-4')}
        style={{ left: percent }}
      />
    </div>
  );
}
