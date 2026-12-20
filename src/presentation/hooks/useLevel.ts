import { useEffect, useState } from 'react';
import type { Unsubscribe } from '@/application/ports';
import { ports } from '../composition';

type Watch = (listener: (level: number) => void) => Promise<Unsubscribe>;

function useWatchedLevel(watch: Watch, enabled: boolean): number {
  const [level, setLevel] = useState(0);
  useEffect(() => {
    if (!enabled) {
      setLevel(0);
      return undefined;
    }
    let stop: Unsubscribe | null = null;
    let cancelled = false;
    watch(setLevel)
      .then((unsubscribe) => {
        if (cancelled) unsubscribe();
        else stop = unsubscribe;
      })
      .catch(() => {
        setLevel(0);
      });
    return () => {
      cancelled = true;
      stop?.();
    };
  }, [watch, enabled]);
  return level;
}

/** Niveau du micro (WebAudio). */
export function useMicrophoneLevel(enabled: boolean): number {
  return useWatchedLevel(ports.media.watchMicrophoneLevel, enabled);
}

/** Niveau de l'audio système (mesuré par FFmpeg côté Rust). */
export function useSystemAudioLevel(enabled: boolean): number {
  return useWatchedLevel(ports.capture.watchSystemAudioLevel, enabled);
}
