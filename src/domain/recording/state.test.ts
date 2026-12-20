import { describe, expect, it } from 'vitest';
import { canTransition, elapsedMs, IDLE_RECORDING, InvalidRecordingTransition, transition } from './state';

describe("machine à états d'enregistrement", () => {
  it('démarre depuis idle', () => {
    const s = transition(IDLE_RECORDING, { type: 'start', at: 1000 });
    expect(s).toEqual({ status: 'recording', accumulatedMs: 0, segmentStartedAt: 1000 });
  });

  it('cumule la durée à travers pause et reprise', () => {
    let s = transition(IDLE_RECORDING, { type: 'start', at: 0 });
    s = transition(s, { type: 'pause', at: 3000 });
    expect(elapsedMs(s, 10_000)).toBe(3000);
    s = transition(s, { type: 'resume', at: 10_000 });
    expect(elapsedMs(s, 12_500)).toBe(5500);
  });

  it('revient à idle à l’arrêt', () => {
    const s = transition(transition(IDLE_RECORDING, { type: 'start', at: 0 }), { type: 'stop', at: 10 });
    expect(s).toEqual(IDLE_RECORDING);
  });

  it('refuse les transitions invalides', () => {
    expect(canTransition(IDLE_RECORDING, 'pause')).toBe(false);
    expect(() => transition(IDLE_RECORDING, { type: 'resume', at: 0 })).toThrow(InvalidRecordingTransition);
    const rec = transition(IDLE_RECORDING, { type: 'start', at: 0 });
    expect(() => transition(rec, { type: 'start', at: 1 })).toThrow(InvalidRecordingTransition);
  });
});
