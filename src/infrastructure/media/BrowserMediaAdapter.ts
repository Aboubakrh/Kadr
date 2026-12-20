import type { IMediaPort } from '@/application/ports';

const CAMERA_CONSTRAINTS: MediaStreamConstraints = {
  video: { width: { ideal: 640 }, height: { ideal: 640 }, facingMode: 'user' },
  audio: false,
};

/** Niveau RMS d'un tampon temporel normalisé sur une échelle perceptive (0..1). */
export function rmsLevel(samples: Float32Array): number {
  let sum = 0;
  for (const sample of samples) sum += sample * sample;
  const rms = Math.sqrt(sum / Math.max(1, samples.length));
  const db = 20 * Math.log10(Math.max(rms, 1e-6));
  return Math.min(1, Math.max(0, (db + 60) / 60));
}

function stopStream(stream: MediaStream): void {
  stream.getTracks().forEach((track) => {
    track.stop();
  });
}

export const browserMedia: IMediaPort = {
  openCamera: () => navigator.mediaDevices.getUserMedia(CAMERA_CONSTRAINTS),

  watchMicrophoneLevel: async (listener) => {
    const stream = await navigator.mediaDevices.getUserMedia({ audio: true, video: false });
    const context = new AudioContext();
    const analyser = context.createAnalyser();
    analyser.fftSize = 1024;
    context.createMediaStreamSource(stream).connect(analyser);
    const buffer = new Float32Array(analyser.fftSize);
    let frame = 0;
    const tick = (): void => {
      analyser.getFloatTimeDomainData(buffer);
      listener(rmsLevel(buffer));
      frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => {
      cancelAnimationFrame(frame);
      stopStream(stream);
      void context.close();
    };
  },

  microphoneLabel: async () => {
    const devices = await navigator.mediaDevices.enumerateDevices();
    const input = devices.find((d) => d.kind === 'audioinput' && d.deviceId === 'default') ?? devices.find((d) => d.kind === 'audioinput');
    const label = input?.label.replace(/^(Default|Par défaut)\s*-\s*/i, '').trim();
    return label !== undefined && label.length > 0 ? label : null;
  },
};
