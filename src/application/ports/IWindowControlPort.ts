import type { AnnotationTool } from '@/domain/annotation';
import type { MonitorInfo } from '@/domain/recording';
import type { ShortcutAction } from '@/domain/settings';
import type { Rect } from '@/domain/shared/geometry';
import type { Unsubscribe } from './types';

export type OverlayPhase = 'hidden' | 'selecting' | 'recording';

export interface OverlayState {
  readonly phase: OverlayPhase;
  readonly tool: AnnotationTool;
  readonly monitor: MonitorInfo | null;
}

export interface IWindowControlPort {
  readonly getOverlayState: () => Promise<OverlayState>;
  readonly onOverlayChange: (listener: (state: OverlayState) => void) => Unsubscribe;
  /** Zones cliquables du calque (px CSS) qui restent actives en mode Souris. */
  readonly setInteractiveRegions: (regions: readonly Rect[]) => Promise<void>;
  readonly onShortcut: (listener: (action: ShortcutAction) => void) => Unsubscribe;
  readonly onFailure: (listener: (message: string) => void) => Unsubscribe;
  readonly startDragging: () => Promise<void>;
}
