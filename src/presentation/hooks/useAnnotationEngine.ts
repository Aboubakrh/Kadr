import { useEffect, useRef } from 'react';
import type { AnnotationStoreHook } from '@/application/stores/useAnnotationStore';
import type { Settings } from '@/domain/settings';
import { AnnotationEngine } from '@/infrastructure/canvas/AnnotationEngine';

/** Relie un canvas au moteur 60 FPS, aux tracés du store et aux réglages d'outil. */
export function useAnnotationEngine(store: AnnotationStoreHook, annotation: Settings['annotation']) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const engineRef = useRef<AnnotationEngine | null>(null);
  const strokes = store((s) => s.history.present);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (canvas === null) return undefined;
    const engine = new AnnotationEngine(canvas, {
      onCommit: (stroke) => {
        store.getState().commit(stroke);
      },
    });
    engineRef.current = engine;
    return () => {
      engine.dispose();
      engineRef.current = null;
    };
  }, [store]);

  useEffect(() => {
    engineRef.current?.configure(annotation);
  }, [annotation]);

  useEffect(() => {
    engineRef.current?.setStrokes(strokes);
  }, [strokes]);

  return canvasRef;
}
