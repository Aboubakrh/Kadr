import { useEffect, useState, type PointerEvent as ReactPointerEvent } from 'react';
import { confirmRegion } from '@/application/useCases';
import { isUsableRegion } from '@/domain/recording';
import { rectFromCorners, type Point, type Rect } from '@/domain/shared/geometry';
import type { Settings } from '@/domain/settings';
import { formatAccelerator } from '@/domain/settings';
import { Keycap } from '../../components/ui';
import { ports, useRecordingStore } from '../../composition';

const point = (event: ReactPointerEvent): Point => ({ x: event.clientX, y: event.clientY });

/** Tracé de la zone à enregistrer ; Échap annule. */
export function RegionSelector({ settings }: { settings: Settings }) {
  const monitor = useRecordingStore((s) => s.overlay.monitor);
  const [origin, setOrigin] = useState<Point | null>(null);
  const [area, setArea] = useState<Rect | null>(null);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') void ports.recorder.cancelRegionSelection();
    };
    window.addEventListener('keydown', onKey);
    return () => {
      window.removeEventListener('keydown', onKey);
    };
  }, []);

  const confirm = (selected: Rect) => {
    if (monitor === null || !isUsableRegion(selected)) return;
    const scale = monitor.scaleFactor;
    const physical: Rect = {
      x: monitor.bounds.x + Math.round(selected.x * scale),
      y: monitor.bounds.y + Math.round(selected.y * scale),
      width: Math.round(selected.width * scale),
      height: Math.round(selected.height * scale),
    };
    void useRecordingStore.getState().run(() => confirmRegion(ports.recorder, settings, monitor.id, physical));
  };

  return (
    <div
      className="absolute inset-0 cursor-crosshair touch-none"
      onPointerDown={(event) => {
        event.currentTarget.setPointerCapture(event.pointerId);
        setOrigin(point(event));
        setArea(null);
      }}
      onPointerMove={(event) => {
        if (origin !== null) setArea(rectFromCorners(origin, point(event)));
      }}
      onPointerUp={() => {
        setOrigin(null);
        if (area !== null) confirm(area);
      }}
    >
      {area === null ? (
        <div className="absolute inset-0 bg-on-surface/40" />
      ) : (
        <div
          className="absolute border-2 border-surface-container-lowest rounded-sm shadow-[0_0_0_9999px_rgba(25,28,30,0.4)]"
          style={{ left: area.x, top: area.y, width: area.width, height: area.height }}
        >
          <span className="absolute -top-8 left-0 px-gutter-sm py-0.5 rounded-sm bg-on-surface text-surface-container-lowest font-label text-label-sm tabular-nums">
            {Math.round(area.width * (monitor?.scaleFactor ?? 1))} x {Math.round(area.height * (monitor?.scaleFactor ?? 1))}
          </span>
        </div>
      )}
      <div className="absolute top-6 left-1/2 -translate-x-1/2 h-10 px-gutter-lg rounded-full bg-surface-container-lowest border border-outline-variant shadow-dock flex items-center gap-gutter-md pointer-events-none">
        <span className="font-label text-label-md text-on-surface">Tracez la zone à enregistrer</span>
        <Keycap label={formatAccelerator('Escape')} />
      </div>
    </div>
  );
}
