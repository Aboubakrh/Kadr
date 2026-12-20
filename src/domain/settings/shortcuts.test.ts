import { describe, expect, it } from 'vitest';
import { acceleratorFromChord, DEFAULT_SHORTCUTS, findConflict, formatAccelerator } from './shortcuts';
import { DEFAULT_SETTINGS, patchSettings } from './settings';

const chord = (code: string, mods: Partial<{ ctrlKey: boolean; shiftKey: boolean; altKey: boolean; metaKey: boolean }> = {}) => ({
  code,
  ctrlKey: false,
  shiftKey: false,
  altKey: false,
  metaKey: false,
  ...mods,
});

describe('raccourcis', () => {
  it('affiche les accélérateurs comme le prototype', () => {
    expect(formatAccelerator(DEFAULT_SHORTCUTS.toggleRecording)).toBe('Ctrl + Shift + R');
    expect(formatAccelerator(DEFAULT_SHORTCUTS.cursor)).toBe('Échap');
  });

  it('construit un accélérateur depuis le clavier', () => {
    expect(acceleratorFromChord(chord('KeyR', { ctrlKey: true, shiftKey: true }))).toBe('CommandOrControl+Shift+R');
    expect(acceleratorFromChord(chord('Digit4', { metaKey: true }))).toBe('CommandOrControl+4');
    expect(acceleratorFromChord(chord('Escape'))).toBe('Escape');
  });

  it('refuse une lettre seule ou une touche inconnue', () => {
    expect(acceleratorFromChord(chord('KeyA'))).toBeNull();
    expect(acceleratorFromChord(chord('ShiftLeft', { shiftKey: true }))).toBeNull();
  });

  it('détecte les conflits', () => {
    expect(findConflict(DEFAULT_SHORTCUTS, 'brush', 'CommandOrControl+Shift+L')).toBe('laser');
    expect(findConflict(DEFAULT_SHORTCUTS, 'brush', 'CommandOrControl+Shift+B')).toBeNull();
  });

  it('applique un correctif partiel immuable', () => {
    const next = patchSettings(DEFAULT_SETTINGS, 'video', { frameRate: 30 });
    expect(next.video).toEqual({ ...DEFAULT_SETTINGS.video, frameRate: 30 });
    expect(DEFAULT_SETTINGS.video.frameRate).toBe(60);
  });
});
