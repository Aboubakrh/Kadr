export type RecordingStatus = 'idle' | 'recording' | 'paused';

export interface RecordingState {
  readonly status: RecordingStatus;
  /** Durée cumulée des segments terminés (ms). */
  readonly accumulatedMs: number;
  /** Horodatage du début du segment en cours, `null` hors enregistrement actif. */
  readonly segmentStartedAt: number | null;
}

export type RecordingEvent =
  | { readonly type: 'start'; readonly at: number }
  | { readonly type: 'pause'; readonly at: number }
  | { readonly type: 'resume'; readonly at: number }
  | { readonly type: 'stop'; readonly at: number };

export type RecordingEventType = RecordingEvent['type'];

export const IDLE_RECORDING: RecordingState = { status: 'idle', accumulatedMs: 0, segmentStartedAt: null };

const ALLOWED: Readonly<Record<RecordingStatus, readonly RecordingEventType[]>> = {
  idle: ['start'],
  recording: ['pause', 'stop'],
  paused: ['resume', 'stop'],
};

export class InvalidRecordingTransition extends Error {
  constructor(
    readonly from: RecordingStatus,
    readonly event: RecordingEventType,
  ) {
    super(`Transition « ${event} » impossible depuis l'état « ${from} »`);
    this.name = 'InvalidRecordingTransition';
  }
}

export function canTransition(state: RecordingState, event: RecordingEventType): boolean {
  return ALLOWED[state.status].includes(event);
}

function closeSegment(state: RecordingState, at: number): number {
  if (state.segmentStartedAt === null) return state.accumulatedMs;
  return state.accumulatedMs + Math.max(0, at - state.segmentStartedAt);
}

export function transition(state: RecordingState, event: RecordingEvent): RecordingState {
  if (!canTransition(state, event.type)) throw new InvalidRecordingTransition(state.status, event.type);
  switch (event.type) {
    case 'start':
      return { status: 'recording', accumulatedMs: 0, segmentStartedAt: event.at };
    case 'pause':
      return { status: 'paused', accumulatedMs: closeSegment(state, event.at), segmentStartedAt: null };
    case 'resume':
      return { status: 'recording', accumulatedMs: state.accumulatedMs, segmentStartedAt: event.at };
    case 'stop':
      return IDLE_RECORDING;
  }
}

export function elapsedMs(state: RecordingState, now: number): number {
  return closeSegment(state, now);
}
