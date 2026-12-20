export type AnnotationTool = 'cursor' | 'brush' | 'laser';

export const ANNOTATION_TOOLS: readonly AnnotationTool[] = ['cursor', 'brush', 'laser'];

/** Le mode Souris laisse passer les clics vers le bureau (click-through). */
export function isPassThroughTool(tool: AnnotationTool): boolean {
  return tool === 'cursor';
}

export const BRUSH_WIDTH_MIN = 2;
export const BRUSH_WIDTH_MAX = 12;
export const DEFAULT_BRUSH_WIDTH = 4;
