import { useCallback, useEffect, useRef, useState } from 'react';

/** État de lecture d'un `<video>` : position, durée, lecture/pause, recherche. */
export function usePlayback(source: string | null, fallbackDurationMs: number) {
  const videoRef = useRef<HTMLVideoElement>(null);
  const [playing, setPlaying] = useState(false);
  const [positionMs, setPositionMs] = useState(0);
  const [durationMs, setDurationMs] = useState(fallbackDurationMs);

  useEffect(() => {
    setPlaying(false);
    setPositionMs(0);
    setDurationMs(fallbackDurationMs);
  }, [source, fallbackDurationMs]);

  useEffect(() => {
    const video = videoRef.current;
    if (video === null) return undefined;
    const sync = () => {
      setPositionMs(video.currentTime * 1000);
      if (Number.isFinite(video.duration)) setDurationMs(video.duration * 1000);
      setPlaying(!video.paused && !video.ended);
    };
    const events = ['timeupdate', 'loadedmetadata', 'play', 'pause', 'ended', 'seeked'] as const;
    events.forEach((name) => {
      video.addEventListener(name, sync);
    });
    return () => {
      events.forEach((name) => {
        video.removeEventListener(name, sync);
      });
    };
  }, [source]);

  const toggle = useCallback(() => {
    const video = videoRef.current;
    if (video === null) return;
    if (video.paused || video.ended) void video.play();
    else video.pause();
  }, []);

  const seekMs = useCallback((ms: number) => {
    const video = videoRef.current;
    if (video === null) return;
    video.currentTime = ms / 1000;
    setPositionMs(ms);
  }, []);

  return { videoRef, playing, positionMs, durationMs, toggle, seekMs };
}
