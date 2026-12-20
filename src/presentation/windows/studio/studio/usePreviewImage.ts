import { useEffect, useState } from 'react';
import type { CaptureTarget } from '@/domain/recording';
import { ports } from '../../../composition';
import { usePageVisible } from '../../../hooks/usePageVisible';

const REFRESH_MS = 1500;

/** Aperçu périodique de la source (image FFmpeg), suspendu quand le Studio est masqué. */
export function usePreviewImage(target: CaptureTarget | null): string | null {
  const [image, setImage] = useState<string | null>(null);
  const visible = usePageVisible();
  const key = target === null ? null : JSON.stringify(target);

  useEffect(() => {
    if (key === null || !visible) return undefined;
    const parsed = JSON.parse(key) as CaptureTarget;
    let cancelled = false;
    let timer = 0;
    const refresh = () => {
      ports.capture
        .preview(parsed)
        .then((url) => {
          if (!cancelled) setImage(url);
        })
        .catch(() => {
          if (!cancelled) setImage(null);
        })
        .finally(() => {
          if (!cancelled) timer = window.setTimeout(refresh, REFRESH_MS);
        });
    };
    refresh();
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [key, visible]);

  return image;
}
