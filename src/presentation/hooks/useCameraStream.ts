import { useEffect, useState } from 'react';
import { ports } from '../composition';

/** Flux caméra actif tant que `enabled` ; libéré au démontage. */
export function useCameraStream(enabled: boolean): MediaStream | null {
  const [stream, setStream] = useState<MediaStream | null>(null);
  useEffect(() => {
    if (!enabled) return undefined;
    let current: MediaStream | null = null;
    let cancelled = false;
    ports.media
      .openCamera()
      .then((opened) => {
        if (cancelled) {
          opened.getTracks().forEach((t) => {
            t.stop();
          });
          return;
        }
        current = opened;
        setStream(opened);
      })
      .catch(() => {
        setStream(null);
      });
    return () => {
      cancelled = true;
      current?.getTracks().forEach((t) => {
        t.stop();
      });
      setStream(null);
    };
  }, [enabled]);
  return stream;
}
