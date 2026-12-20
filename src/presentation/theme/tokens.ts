import { ANNOTATION_COLORS } from '../../domain/annotation/palette';

/** Tokens Material Design 3 (Light) extraits des prototypes Stitch. */
export const colors = {
  primary: ANNOTATION_COLORS.red,
  'on-primary': '#FFFFFF',
  'primary-container': '#FCE8E6',
  'on-primary-container': '#CB2D23',
  'annotation-blue': ANNOTATION_COLORS.blue,
  'annotation-green': ANNOTATION_COLORS.green,
  surface: '#F8F9FA',
  'surface-container-lowest': '#FFFFFF',
  'surface-container': '#EEF1F4',
  'secondary-container': '#E2E7EC',
  'on-secondary-container': ANNOTATION_COLORS.black,
  'on-surface': ANNOTATION_COLORS.black,
  'on-surface-variant': '#5E656B',
  'outline-variant': '#DDE2E7',
} as const;

export const radii = { sm: '8px', md: '12px', lg: '16px', full: '9999px' } as const;

export const spacing = {
  'gutter-xs': '4px',
  'gutter-sm': '8px',
  'gutter-md': '12px',
  'gutter-lg': '16px',
  'gutter-xl': '24px',
  'gutter-2xl': '32px',
} as const;

type TypeScale = readonly [string, { lineHeight: string; letterSpacing: string; fontWeight: string }];

const type = (size: number, line: number, tracking: number, weight: 400 | 500): TypeScale => [
  `${size}px`,
  { lineHeight: `${line}px`, letterSpacing: `${tracking}px`, fontWeight: String(weight) },
];

export const typography = {
  'headline-md': type(24, 32, -0.2, 500),
  'title-lg': type(20, 28, -0.1, 500),
  'title-md': type(16, 24, 0, 500),
  'title-sm': type(14, 20, 0.1, 500),
  'body-md': type(14, 20, 0.15, 400),
  'body-sm': type(13, 18, 0.2, 400),
  'label-lg': type(14, 20, 0.1, 500),
  'label-md': type(13, 18, 0.1, 500),
  'label-sm': type(12, 16, 0.2, 500),
  'mono-md': type(13, 18, 0, 500),
} as const;

export const motion = {
  duration: { 'state-change': '120ms', 'surface-enter': '200ms' },
  easing: { 'state-change': 'ease-out', 'surface-enter': 'cubic-bezier(0.2, 0, 0, 1)' },
} as const;

export const shadows = {
  bubble: '0 2px 8px rgba(25,28,30,0.12)',
  dock: '0 2px 8px rgba(25,28,30,0.08)',
  popover: '0 4px 16px rgba(25,28,30,0.10)',
} as const;

export const fonts = {
  headline: ['"Roboto"', 'sans-serif'],
  title: ['"Roboto"', 'sans-serif'],
  body: ['"Roboto"', 'sans-serif'],
  label: ['"Roboto"', 'sans-serif'],
  mono: ['"Roboto Mono"', 'monospace'],
} as const;
