import type { TrimRange } from '@/application/ports';
import { useRailDrag } from '../../../hooks/useRailDrag';

interface TrimRailProps {
  readonly range: TrimRange;
  readonly durationMs: number;
  readonly positionMs: number;
  readonly onChange: (range: TrimRange) => void;
}

const MIN_SPAN_MS = 500;

/** Rail de découpe : deux poignées délimitent la partie conservée. */
export function TrimRail({ range, durationMs, positionMs, onChange }: TrimRailProps) {
  const pct = (ms: number) => `${(durationMs > 0 ? ms / durationMs : 0) * 100}%`;
  const { ref, handlers } = useRailDrag((fraction) => {
    const ms = fraction * durationMs;
    const nearStart = Math.abs(ms - range.startMs) <= Math.abs(ms - range.endMs);
    onChange(
      nearStart
        ? { startMs: Math.min(ms, range.endMs - MIN_SPAN_MS), endMs: range.endMs }
        : { startMs: range.startMs, endMs: Math.max(ms, range.startMs + MIN_SPAN_MS) },
    );
  });
  return (
    <div ref={ref} {...handlers} role="group" aria-label="Découpe" className="flex-1 h-5 flex items-center cursor-pointer relative touch-none">
      <div className="w-full h-1 rounded-full bg-outline-variant relative">
        <div className="absolute h-1 rounded-full bg-primary" style={{ left: pct(range.startMs), width: pct(range.endMs - range.startMs) }} />
      </div>
      <div className="absolute w-px h-3 bg-on-surface -translate-x-1/2" style={{ left: pct(positionMs) }} />
      {[range.startMs, range.endMs].map((ms, index) => (
        <div
          key={index}
          aria-hidden="true"
          className="absolute w-1.5 h-5 rounded-full bg-primary -translate-x-1/2"
          style={{ left: pct(ms) }}
        />
      ))}
    </div>
  );
}
