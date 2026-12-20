import type { Point } from '../shared/geometry';

export interface LaserPoint extends Point {
  readonly t: number;
}

export type LaserTrail = readonly LaserPoint[];

export const DEFAULT_LASER_LIFETIME_MS = 500;
export const LASER_LIFETIMES_MS: readonly number[] = [300, 500, 1000];
export const LASER_MAX_WIDTH = 4;
export const LASER_MAX_OPACITY = 0.72;

export interface LaserSegment {
  readonly from: Point;
  readonly to: Point;
  readonly opacity: number;
  readonly width: number;
}

export function addLaserPoint(trail: LaserTrail, point: LaserPoint): LaserTrail {
  return [...trail, point];
}

/** Supprime les points plus anciens que la durée de vie de la traînée. */
export function pruneLaserTrail(trail: LaserTrail, now: number, lifetimeMs: number): LaserTrail {
  const firstAlive = trail.findIndex((p) => now - p.t <= lifetimeMs);
  if (firstAlive === -1) return [];
  return firstAlive === 0 ? trail : trail.slice(firstAlive);
}

function freshness(point: LaserPoint, now: number, lifetimeMs: number): number {
  return Math.max(0, 1 - (now - point.t) / lifetimeMs);
}

/** Dégradé d'opacité et d'épaisseur : la queue s'efface, la tête reste nette. */
export function laserSegments(trail: LaserTrail, now: number, lifetimeMs: number): LaserSegment[] {
  const segments: LaserSegment[] = [];
  for (let i = 1; i < trail.length; i += 1) {
    const from = trail[i - 1];
    const to = trail[i];
    if (from === undefined || to === undefined) continue;
    const f = freshness(to, now, lifetimeMs);
    if (f <= 0) continue;
    segments.push({ from, to, opacity: f * LASER_MAX_OPACITY, width: Math.max(0.5, f * LASER_MAX_WIDTH) });
  }
  return segments;
}
