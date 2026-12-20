import { describe, expect, it } from 'vitest';
import { rmsLevel } from './BrowserMediaAdapter';

describe('rmsLevel', () => {
  it('renvoie 0 pour le silence et 1 pour un signal plein', () => {
    expect(rmsLevel(new Float32Array(64))).toBe(0);
    expect(rmsLevel(new Float32Array(64).fill(1))).toBe(1);
  });

  it('place -30 dBFS au milieu de l’échelle', () => {
    const amplitude = 10 ** (-30 / 20);
    expect(rmsLevel(new Float32Array(64).fill(amplitude))).toBeCloseTo(0.5, 3);
  });
});
