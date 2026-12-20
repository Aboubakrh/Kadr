import { addLaserPoint, appendPoint, createStroke, pruneLaserTrail } from '@/domain/annotation';
import type { AnnotationColorId, AnnotationTool, LaserTrail, Stroke } from '@/domain/annotation';
import type { Point } from '@/domain/shared/geometry';
import { drawLaser, drawStroke } from './renderer';

export interface EngineOptions {
  readonly onCommit: (stroke: Stroke) => void;
}

export interface ToolSettings {
  readonly tool: AnnotationTool;
  readonly color: AnnotationColorId;
  readonly brushWidth: number;
  readonly laserLifetimeMs: number;
}

/**
 * Moteur Canvas 2D cadencé par `requestAnimationFrame` (60 FPS) :
 * ne redessine que lorsque la scène change ou que la traînée laser vit.
 */
export class AnnotationEngine {
  private readonly ctx: CanvasRenderingContext2D;
  private strokes: readonly Stroke[] = [];
  private active: Stroke | null = null;
  private trail: LaserTrail = [];
  private pointer: Point | null = null;
  private settings: ToolSettings = { tool: 'cursor', color: 'blue', brushWidth: 4, laserLifetimeMs: 500 };
  private dirty = true;
  private frame = 0;
  private readonly resizeObserver: ResizeObserver;

  constructor(
    private readonly canvas: HTMLCanvasElement,
    private readonly options: EngineOptions,
  ) {
    const ctx = canvas.getContext('2d');
    if (ctx === null) throw new Error('Canvas 2D indisponible');
    this.ctx = ctx;
    this.resizeObserver = new ResizeObserver(() => {
      this.resize();
    });
    this.resizeObserver.observe(canvas);
    canvas.addEventListener('pointerdown', this.onDown);
    canvas.addEventListener('pointermove', this.onMove);
    canvas.addEventListener('pointerup', this.onUp);
    canvas.addEventListener('pointercancel', this.onUp);
    canvas.addEventListener('pointerleave', this.onLeave);
    this.resize();
    this.frame = requestAnimationFrame(this.loop);
  }

  configure(settings: ToolSettings): void {
    if (settings.tool !== this.settings.tool) {
      this.finishStroke();
      this.trail = [];
      this.pointer = null;
    }
    this.settings = settings;
    this.dirty = true;
  }

  setStrokes(strokes: readonly Stroke[]): void {
    this.strokes = strokes;
    this.dirty = true;
  }

  dispose(): void {
    cancelAnimationFrame(this.frame);
    this.resizeObserver.disconnect();
    this.canvas.removeEventListener('pointerdown', this.onDown);
    this.canvas.removeEventListener('pointermove', this.onMove);
    this.canvas.removeEventListener('pointerup', this.onUp);
    this.canvas.removeEventListener('pointercancel', this.onUp);
    this.canvas.removeEventListener('pointerleave', this.onLeave);
  }

  private resize(): void {
    const ratio = window.devicePixelRatio;
    const { width, height } = this.canvas.getBoundingClientRect();
    this.canvas.width = Math.round(width * ratio);
    this.canvas.height = Math.round(height * ratio);
    this.ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
    this.dirty = true;
  }

  private point(event: PointerEvent): Point {
    const rect = this.canvas.getBoundingClientRect();
    return { x: event.clientX - rect.left, y: event.clientY - rect.top };
  }

  private readonly onDown = (event: PointerEvent): void => {
    if (this.settings.tool !== 'brush' || event.button !== 0) return;
    this.canvas.setPointerCapture(event.pointerId);
    const { color, brushWidth } = this.settings;
    this.active = createStroke(crypto.randomUUID(), color, brushWidth, this.point(event));
    this.dirty = true;
  };

  private readonly onMove = (event: PointerEvent): void => {
    const point = this.point(event);
    if (this.settings.tool === 'laser') {
      this.pointer = point;
      this.trail = addLaserPoint(this.trail, { ...point, t: performance.now() });
    } else if (this.active !== null) {
      this.active = appendPoint(this.active, point);
    }
    this.dirty = true;
  };

  private readonly onUp = (): void => {
    this.finishStroke();
  };

  private readonly onLeave = (): void => {
    this.pointer = null;
    this.dirty = true;
  };

  private finishStroke(): void {
    if (this.active === null) return;
    const stroke = this.active;
    this.active = null;
    this.options.onCommit(stroke);
  }

  private readonly loop = (now: number): void => {
    this.trail = pruneLaserTrail(this.trail, now, this.settings.laserLifetimeMs);
    const laserAlive = this.trail.length > 0 || this.pointer !== null;
    if (this.dirty || laserAlive) {
      this.render(now);
      this.dirty = laserAlive;
    }
    this.frame = requestAnimationFrame(this.loop);
  };

  private render(now: number): void {
    const { width, height } = this.canvas;
    this.ctx.save();
    this.ctx.setTransform(1, 0, 0, 1, 0, 0);
    this.ctx.clearRect(0, 0, width, height);
    this.ctx.restore();
    for (const stroke of this.strokes) drawStroke(this.ctx, stroke);
    if (this.active !== null) drawStroke(this.ctx, this.active);
    if (this.settings.tool === 'laser') drawLaser(this.ctx, this.trail, now, this.settings.laserLifetimeMs, this.pointer);
  }
}
