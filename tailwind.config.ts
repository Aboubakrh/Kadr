import type { Config } from 'tailwindcss';
import { colors, fonts, motion, radii, shadows, spacing, typography } from './src/presentation/theme/tokens';

export default {
  content: ['./*.html', './src/**/*.{ts,tsx}'],
  theme: {
    extend: {
      colors,
      borderRadius: radii,
      spacing,
      fontFamily: Object.fromEntries(Object.entries(fonts).map(([k, v]) => [k, [...v]])),
      fontSize: Object.fromEntries(Object.entries(typography).map(([k, [size, rest]]) => [k, [size, { ...rest }]])),
      boxShadow: shadows,
      transitionDuration: motion.duration,
      transitionDelay: { 'state-change': '0ms', 'surface-enter': '0ms' },
      transitionTimingFunction: motion.easing,
    },
  },
  plugins: [],
} satisfies Config;
