import { describe, expect, it } from 'vitest';
import { canUndo, clearStrokes, commitStroke, EMPTY_HISTORY, HISTORY_LIMIT, undo } from './history';
import { appendPoint, createStroke } from './stroke';

const stroke = (id: string) => createStroke(id, 'blue', 4, { x: 0, y: 0 });

describe('historique des tracés', () => {
  it('annule le dernier tracé', () => {
    const h = commitStroke(commitStroke(EMPTY_HISTORY, stroke('a')), stroke('b'));
    expect(undo(h).present.map((s) => s.id)).toEqual(['a']);
  });

  it("rend l'effacement complet annulable", () => {
    const h = clearStrokes(commitStroke(EMPTY_HISTORY, stroke('a')));
    expect(h.present).toEqual([]);
    expect(undo(h).present.map((s) => s.id)).toEqual(['a']);
  });

  it("ignore l'annulation sur un historique vide", () => {
    expect(undo(EMPTY_HISTORY)).toBe(EMPTY_HISTORY);
    expect(canUndo(EMPTY_HISTORY)).toBe(false);
  });

  it("borne la taille de l'historique", () => {
    let h = EMPTY_HISTORY;
    for (let i = 0; i < HISTORY_LIMIT + 20; i += 1) h = commitStroke(h, stroke(String(i)));
    expect(h.past).toHaveLength(HISTORY_LIMIT);
  });

  it('filtre les points trop proches', () => {
    const s = appendPoint(appendPoint(stroke('a'), { x: 0.5, y: 0.5 }), { x: 5, y: 5 });
    expect(s.points).toHaveLength(2);
  });
});
