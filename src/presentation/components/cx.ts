/** Concatène des classes en ignorant les valeurs vides. */
export function cx(...classes: readonly (string | false | null | undefined)[]): string {
  return classes.filter(Boolean).join(' ');
}

export const STATE_TRANSITION = 'transition-colors duration-state-change ease-state-change';
