import { distance, type Point } from '../shared/geometry';
import type { AnnotationColorId } from './palette';

export interface Stroke {
  readonly id: string;
  readonly color: AnnotationColorId;
  readonly width: number;
  readonly points: readonly Point[];
}

/** Distance minimale entre deux points capturés : filtre le bruit du capteur. */
export const MIN_POINT_SPACING = 1.5;

export function createStroke(id: string, color: AnnotationColorId, width: number, start: Point): Stroke {
  return { id, color, width, points: [start] };
}

export function appendPoint(stroke: Stroke, point: Point, minSpacing = MIN_POINT_SPACING): Stroke {
  const last = stroke.points[stroke.points.length - 1];
  if (last !== undefined && distance(last, point) < minSpacing) {
    return stroke;
  }
  return { ...stroke, points: [...stroke.points, point] };
}
