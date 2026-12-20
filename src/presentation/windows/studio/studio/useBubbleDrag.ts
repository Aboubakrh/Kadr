import { useRef, useState, type PointerEvent as ReactPointerEvent, type RefObject } from 'react';
import { clamp, type Point } from '@/domain/shared/geometry';

interface BubbleDragOptions {
  readonly stageRef: RefObject<HTMLElement | null>;
  readonly size: number;
  readonly margin: number;
  readonly anchor: Point;
  readonly onDrop: (anchor: Point) => void;
}

/** Déplacement de la bulle dans la scène ; la position est exprimée en ancre normalisée. */
export function useBubbleDrag({ stageRef, size, margin, anchor, onDrop }: BubbleDragOptions) {
  const [dragAnchor, setDragAnchor] = useState<Point | null>(null);
  const grab = useRef<Point>({ x: 0, y: 0 });

  const toAnchor = (clientX: number, clientY: number): Point | null => {
    const stage = stageRef.current?.getBoundingClientRect();
    if (stage === undefined) return null;
    const spanX = Math.max(1, stage.width - size - 2 * margin);
    const spanY = Math.max(1, stage.height - size - 2 * margin);
    return {
      x: clamp((clientX - stage.left - grab.current.x - margin) / spanX, 0, 1),
      y: clamp((clientY - stage.top - grab.current.y - margin) / spanY, 0, 1),
    };
  };

  const current = dragAnchor ?? anchor;
  const style = {
    left: `calc(${margin}px + (100% - ${size + 2 * margin}px) * ${current.x})`,
    top: `calc(${margin}px + (100% - ${size + 2 * margin}px) * ${current.y})`,
    width: size,
    height: size,
  };

  const handlers = {
    onPointerDown: (event: ReactPointerEvent<HTMLElement>) => {
      const rect = event.currentTarget.getBoundingClientRect();
      grab.current = { x: event.clientX - rect.left, y: event.clientY - rect.top };
      event.currentTarget.setPointerCapture(event.pointerId);
      setDragAnchor(anchor);
    },
    onPointerMove: (event: ReactPointerEvent<HTMLElement>) => {
      if (dragAnchor === null) return;
      setDragAnchor(toAnchor(event.clientX, event.clientY) ?? dragAnchor);
    },
    onPointerUp: () => {
      if (dragAnchor !== null) onDrop(dragAnchor);
      setDragAnchor(null);
    },
  };

  return { style, handlers };
}
