import { useEffect, useRef } from 'react';
import type { Rect } from '@/domain/shared/geometry';
import { ports } from '../../composition';

/**
 * Transmet au backend les rectangles des éléments cliquables (dock, popover) :
 * en mode Souris, seul le reste du calque laisse passer les clics.
 */
export function useInteractiveRegions<T extends HTMLElement>(active: boolean) {
  const ref = useRef<T>(null);
  useEffect(() => {
    const root = ref.current;
    if (!active || root === null) return undefined;
    const report = () => {
      const regions: Rect[] = [];
      root.querySelectorAll<HTMLElement>('[data-interactive]').forEach((element) => {
        const { x, y, width, height } = element.getBoundingClientRect();
        if (width > 0 && height > 0) regions.push({ x, y, width, height });
      });
      void ports.windows.setInteractiveRegions(regions);
    };
    const resize = new ResizeObserver(report);
    const mutations = new MutationObserver(() => {
      root.querySelectorAll('[data-interactive]').forEach((el) => {
        resize.observe(el);
      });
      report();
    });
    root.querySelectorAll('[data-interactive]').forEach((el) => {
      resize.observe(el);
    });
    mutations.observe(root, { childList: true, subtree: true });
    window.addEventListener('resize', report);
    report();
    return () => {
      resize.disconnect();
      mutations.disconnect();
      window.removeEventListener('resize', report);
    };
  }, [active]);
  return ref;
}
