import {
  ANNOTATION_COLORS,
  LASER_COLOR,
  laserSegments,
  smoothPath,
  type LaserTrail,
  type Stroke,
} from '@/domain/annotation';
import type { Point } from '@/domain/shared/geometry';

const LASER_HALO_RADIUS = 10;
const LASER_DOT_RADIUS = 5;
const LASER_HALO_OPACITY = 0.16;

export function drawStroke(ctx: CanvasRenderingContext2D, stroke: Stroke): void {
  const commands = smoothPath(stroke.points);
  ctx.strokeStyle = ANNOTATION_COLORS[stroke.color];
  ctx.fillStyle = ANNOTATION_COLORS[stroke.color];
  ctx.lineWidth = stroke.width;
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';
  ctx.beginPath();
  for (const command of commands) {
    switch (command.kind) {
      case 'dot':
        ctx.arc(command.at.x, command.at.y, stroke.width / 2, 0, Math.PI * 2);
        ctx.fill();
        return;
      case 'move':
        ctx.moveTo(command.to.x, command.to.y);
        break;
      case 'line':
        ctx.lineTo(command.to.x, command.to.y);
        break;
      case 'quad':
        ctx.quadraticCurveTo(command.control.x, command.control.y, command.to.x, command.to.y);
        break;
    }
  }
  ctx.stroke();
}

/** Traînée dégradée puis point lumineux à la position courante du pointeur. */
export function drawLaser(
  ctx: CanvasRenderingContext2D,
  trail: LaserTrail,
  now: number,
  lifetimeMs: number,
  pointer: Point | null,
): void {
  ctx.lineCap = 'round';
  ctx.strokeStyle = LASER_COLOR;
  for (const segment of laserSegments(trail, now, lifetimeMs)) {
    ctx.globalAlpha = segment.opacity;
    ctx.lineWidth = segment.width;
    ctx.beginPath();
    ctx.moveTo(segment.from.x, segment.from.y);
    ctx.lineTo(segment.to.x, segment.to.y);
    ctx.stroke();
  }
  if (pointer !== null) {
    ctx.fillStyle = LASER_COLOR;
    ctx.globalAlpha = LASER_HALO_OPACITY;
    ctx.beginPath();
    ctx.arc(pointer.x, pointer.y, LASER_HALO_RADIUS, 0, Math.PI * 2);
    ctx.fill();
    ctx.globalAlpha = 1;
    ctx.beginPath();
    ctx.arc(pointer.x, pointer.y, LASER_DOT_RADIUS, 0, Math.PI * 2);
    ctx.fill();
  }
  ctx.globalAlpha = 1;
}
