import { midpoint, type Point } from '../shared/geometry';

export type PathCommand =
  | { readonly kind: 'dot'; readonly at: Point }
  | { readonly kind: 'move'; readonly to: Point }
  | { readonly kind: 'line'; readonly to: Point }
  | { readonly kind: 'quad'; readonly control: Point; readonly to: Point };

/**
 * Lissage par courbes de Bézier quadratiques passant par les points milieux :
 * chaque point capturé devient le point de contrôle d'une courbe reliant
 * les milieux des segments adjacents, ce qui garantit une tangente continue.
 */
export function smoothPath(points: readonly Point[]): PathCommand[] {
  const [first, second] = points;
  if (first === undefined) return [];
  if (second === undefined) return [{ kind: 'dot', at: first }];
  if (points.length === 2) return [{ kind: 'move', to: first }, { kind: 'line', to: second }];

  const commands: PathCommand[] = [
    { kind: 'move', to: first },
    { kind: 'line', to: midpoint(first, second) },
  ];
  for (let i = 1; i < points.length - 1; i += 1) {
    const control = points[i];
    const next = points[i + 1];
    if (control === undefined || next === undefined) continue;
    commands.push({ kind: 'quad', control, to: midpoint(control, next) });
  }
  const last = points[points.length - 1];
  if (last !== undefined) commands.push({ kind: 'line', to: last });
  return commands;
}
