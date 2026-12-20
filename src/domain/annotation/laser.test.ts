import { describe, expect, it } from 'vitest';
import { addLaserPoint, LASER_MAX_OPACITY, LASER_MAX_WIDTH, laserSegments, pruneLaserTrail, type LaserTrail } from './laser';

const trail: LaserTrail = [
  { x: 0, y: 0, t: 0 },
  { x: 1, y: 0, t: 200 },
  { x: 2, y: 0, t: 400 },
  { x: 3, y: 0, t: 600 },
];

describe('laser', () => {
  it('ajoute les points sans muter la traînée', () => {
    const next = addLaserPoint(trail, { x: 4, y: 0, t: 700 });
    expect(next).toHaveLength(5);
    expect(trail).toHaveLength(4);
  });

  it('supprime les points de plus de 500 ms', () => {
    expect(pruneLaserTrail(trail, 750, 500).map((p) => p.t)).toEqual([400, 600]);
  });

  it('conserve la traînée si tous les points sont récents', () => {
    expect(pruneLaserTrail(trail, 450, 500)).toBe(trail);
  });

  it('vide la traînée quand tout a expiré', () => {
    expect(pruneLaserTrail(trail, 5000, 500)).toEqual([]);
  });

  it('applique un dégradé croissant vers la tête', () => {
    const segments = laserSegments(trail, 600, 500);
    expect(segments).toHaveLength(3);
    const older = segments[0];
    const head = segments.at(-1);
    expect(older?.opacity).toBeLessThan(head?.opacity ?? 0);
    expect(older?.width).toBeLessThan(head?.width ?? 0);
    expect(head?.opacity).toBeCloseTo(LASER_MAX_OPACITY);
    expect(head?.width).toBeCloseTo(LASER_MAX_WIDTH);
  });
});
