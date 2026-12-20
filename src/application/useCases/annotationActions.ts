import type { AnnotationTool } from '@/domain/annotation';
import type { AnnotationStore } from '../stores/useAnnotationStore';
import type { SettingsStore } from '../stores/useSettingsStore';

/** Le mode est un réglage partagé : Rust en déduit le click-through du calque. */
export function toggleAnnotationMode(settings: Pick<SettingsStore, 'update'>, tool: AnnotationTool): Promise<void> {
  return settings.update('annotation', { tool });
}

export function undoStroke(annotations: Pick<AnnotationStore, 'undo'>): void {
  annotations.undo();
}

export function clearAnnotations(annotations: Pick<AnnotationStore, 'clear'>): void {
  annotations.clear();
}
