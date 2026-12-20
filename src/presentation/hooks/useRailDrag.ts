import { useCallback, useRef, type PointerEvent as ReactPointerEvent } from 'react';
import { clamp } from '@/domain/shared/geometry';

/** Convertit un glisser horizontal sur un rail en fraction 0..1. */
export function useRailDrag(onFraction: (fraction: number) => void) {
  const ref = useRef<HTMLDivElement>(null);
  const dragging = useRef(false);

  const emit = useCallback(
    (clientX: number) => {
      const rect = ref.current?.getBoundingClientRect();
      if (rect === undefined || rect.width === 0) return;
      onFraction(clamp((clientX - rect.left) / rect.width, 0, 1));
    },
    [onFraction],
  );

  const handlers = {
    onPointerDown: (event: ReactPointerEvent<HTMLDivElement>) => {
      dragging.current = true;
      event.currentTarget.setPointerCapture(event.pointerId);
      emit(event.clientX);
    },
    onPointerMove: (event: ReactPointerEvent<HTMLDivElement>) => {
      if (dragging.current) emit(event.clientX);
    },
    onPointerUp: () => {
      dragging.current = false;
    },
  };

  return { ref, handlers };
}
