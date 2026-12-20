import { describe, expect, it } from 'vitest';
import { smoothPath } from './smoothing';

describe('smoothPath', () => {
  it('renvoie une liste vide sans point', () => {
    expect(smoothPath([])).toEqual([]);
  });

  it('dessine un point isolé', () => {
    expect(smoothPath([{ x: 2, y: 3 }])).toEqual([{ kind: 'dot', at: { x: 2, y: 3 } }]);
  });

  it('relie deux points par un segment', () => {
    expect(smoothPath([{ x: 0, y: 0 }, { x: 10, y: 0 }])).toEqual([
      { kind: 'move', to: { x: 0, y: 0 } },
      { kind: 'line', to: { x: 10, y: 0 } },
    ]);
  });

  it('utilise les points capturés comme contrôles et les milieux comme extrémités', () => {
    const path = smoothPath([{ x: 0, y: 0 }, { x: 10, y: 10 }, { x: 20, y: 0 }, { x: 30, y: 10 }]);
    expect(path).toEqual([
      { kind: 'move', to: { x: 0, y: 0 } },
      { kind: 'line', to: { x: 5, y: 5 } },
      { kind: 'quad', control: { x: 10, y: 10 }, to: { x: 15, y: 5 } },
      { kind: 'quad', control: { x: 20, y: 0 }, to: { x: 25, y: 5 } },
      { kind: 'line', to: { x: 30, y: 10 } },
    ]);
  });

  it('termine exactement sur le dernier point capturé', () => {
    const points = Array.from({ length: 8 }, (_, i) => ({ x: i * 3, y: (i % 2) * 4 }));
    const last = smoothPath(points).at(-1);
    expect(last).toEqual({ kind: 'line', to: points.at(-1) });
  });
});
