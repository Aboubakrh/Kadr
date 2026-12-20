import { describe, expect, it, vi } from 'vitest';
import { DEFAULT_SETTINGS, patchSettings } from '@/domain/settings';
import { IDLE_RECORDING } from '@/domain/recording';
import type { IRecorderPort } from '../ports';
import { CaptureSelectionError, startRecording } from './startRecording';
import { exportFileName } from './libraryActions';

function recorder(): IRecorderPort {
  return {
    getState: vi.fn(() => Promise.resolve(IDLE_RECORDING)),
    start: vi.fn(() => Promise.resolve(IDLE_RECORDING)),
    pause: vi.fn(() => Promise.resolve(IDLE_RECORDING)),
    resume: vi.fn(() => Promise.resolve(IDLE_RECORDING)),
    stop: vi.fn(() => Promise.reject(new Error('inutilisé'))),
    beginRegionSelection: vi.fn(() => Promise.resolve()),
    cancelRegionSelection: vi.fn(() => Promise.resolve()),
    onStateChange: vi.fn(() => () => undefined),
  };
}

describe('startRecording', () => {
  it("démarre l'écran choisi avec les sources audio", async () => {
    const port = recorder();
    await startRecording(port, DEFAULT_SETTINGS, { monitorId: 'm1', windowId: null, systemPicker: false });
    expect(port.start).toHaveBeenCalledWith({ target: { kind: 'screen', monitorId: 'm1' }, microphone: true, systemAudio: true });
  });

  it('ouvre la sélection en mode Zone', async () => {
    const port = recorder();
    const settings = patchSettings(DEFAULT_SETTINGS, 'capture', { mode: 'region' });
    await startRecording(port, settings, { monitorId: 'm1', windowId: null, systemPicker: false });
    expect(port.beginRegionSelection).toHaveBeenCalledWith('m1');
    expect(port.start).not.toHaveBeenCalled();
  });

  it('exige une fenêtre en mode Fenêtre', async () => {
    const settings = patchSettings(DEFAULT_SETTINGS, 'capture', { mode: 'window' });
    await expect(startRecording(recorder(), settings, { monitorId: 'm1', windowId: null, systemPicker: false })).rejects.toBeInstanceOf(CaptureSelectionError);
  });

  it('laisse le système choisir la fenêtre sous Wayland', async () => {
    const port = recorder();
    const settings = patchSettings(DEFAULT_SETTINGS, 'capture', { mode: 'window' });
    await startRecording(port, settings, { monitorId: 'm1', windowId: null, systemPicker: true });
    expect(port.start).toHaveBeenCalledWith({ target: { kind: 'window', windowId: null }, microphone: true, systemAudio: true });
  });
});

describe('exportFileName', () => {
  it('nettoie les caractères interdits', () => {
    expect(exportFileName({ title: 'Démo : 1/2' })).toBe('Démo - 1-2.mp4');
    expect(exportFileName({ title: '  ' })).toBe('Kadr.mp4');
  });
});
