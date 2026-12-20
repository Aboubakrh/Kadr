import { cx } from '../cx';

const SEGMENTS = 10;

interface LevelMeterProps {
  /** Niveau normalisé 0..1. */
  readonly level: number;
}

/** VU-mètre minimaliste en dix segments horizontaux. */
export function LevelMeter({ level }: LevelMeterProps) {
  const lit = Math.round(Math.min(1, Math.max(0, level)) * SEGMENTS);
  return (
    <div className="grid grid-cols-10 gap-gutter-xs" aria-hidden="true">
      {Array.from({ length: SEGMENTS }, (_, index) => (
        <span key={index} className={cx('h-1 rounded-full', index < lit ? 'bg-on-surface' : 'bg-outline-variant')} />
      ))}
    </div>
  );
}
