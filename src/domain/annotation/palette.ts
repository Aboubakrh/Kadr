export const ANNOTATION_COLORS = {
  black: '#191C1E',
  red: '#D93025',
  blue: '#1A73E8',
  green: '#188038',
} as const;

export type AnnotationColorId = keyof typeof ANNOTATION_COLORS;

export const ANNOTATION_COLOR_ORDER: readonly AnnotationColorId[] = ['black', 'red', 'blue', 'green'];

export const LASER_COLOR = ANNOTATION_COLORS.red;

export function isAnnotationColorId(value: string): value is AnnotationColorId {
  return Object.prototype.hasOwnProperty.call(ANNOTATION_COLORS, value);
}
