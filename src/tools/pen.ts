import type Konva from "konva";

import { createPen } from "../canvas/shapes";
import { AddCommand } from "../history/commands";
import type { Point, Tool, ToolContext } from "./tool";

/** Points closer than this to the previous one are skipped while drawing. */
const MIN_POINT_DISTANCE = 1.5;
/** Distance in px between the points that make up a smoothed curve. */
const CURVE_STEP = 3;
/** Turns sharper than this (in radians) stay corners, e.g. in a check mark. */
const CORNER_ANGLE = Math.PI / 3;
/** Max deviation in px allowed when simplifying a finished stroke. */
const SIMPLIFY_TOLERANCE = 0.1;

export class PenTool implements Tool {
  private line: Konva.Line | undefined;
  /** Mouse positions of the current stroke, as `[x0, y0, x1, y1, ...]`. */
  private path: number[] = [];

  constructor(private readonly ctx: ToolContext) {}

  down(p: Point): void {
    const { color, strokeWidth } = this.ctx.settings.current;
    this.line = createPen(color, strokeWidth, p.x, p.y);
    this.path = [p.x, p.y];
    this.ctx.annotations.add(this.line);
  }

  move(p: Point): void {
    if (!this.line) return;
    const [lastX, lastY] = this.path.slice(-2);
    if (Math.hypot(p.x - lastX, p.y - lastY) < MIN_POINT_DISTANCE) return;
    this.path.push(p.x, p.y);
    this.line.points(smooth(this.path));
  }

  up(): void {
    const line = this.line;
    this.line = undefined;
    if (!line) return;
    line.points(simplify(line.points(), SIMPLIFY_TOLERANCE));
    this.ctx.history.record(new AddCommand(this.ctx.annotations, [line]));
  }
}

/**
 * Mouse positions are often far apart, so connecting them with straight lines looks
 * angular. This connects them with curves instead, except at sharp corners.
 */
export function smooth(points: number[]): number[] {
  const count = points.length / 2;
  if (count <= 2) return points;

  /** Length and direction of the straight line from position `i` to the next one. */
  const line = (i: number) => {
    const dx = points[i * 2 + 2] - points[i * 2];
    const dy = points[i * 2 + 3] - points[i * 2 + 1];
    const length = Math.hypot(dx, dy);
    return { length, x: dx / length, y: dy / length };
  };

  /** Direction of the curve at position `i`, or `undefined` at the ends and at corners. */
  const direction = (i: number) => {
    if (i === 0 || i === count - 1) return undefined;
    const before = line(i - 1);
    const after = line(i);
    if (before.x * after.x + before.y * after.y < Math.cos(CORNER_ANGLE)) return undefined;
    // The shorter line is closer to the curve's direction here, so it counts more.
    const x = before.x * after.length + after.x * before.length;
    const y = before.y * after.length + after.y * before.length;
    const length = Math.hypot(x, y);
    return { x: x / length, y: y / length };
  };

  const result = points.slice(0, 2);
  for (let i = 0; i < count - 1; i++) {
    const { length, ...straight } = line(i);
    const start = direction(i) ?? straight;
    const end = direction(i + 1) ?? straight;
    const [x0, y0, x1, y1] = points.slice(i * 2, i * 2 + 4);
    const steps = Math.ceil(length / CURVE_STEP);
    for (let step = 1; step <= steps; step++) {
      // Cubic Hermite curve: leaves in the `start` direction and arrives in the `end` direction.
      const t = step / steps;
      const along = t * t * (3 - 2 * t);
      const leave = t * (1 - t) ** 2 * length;
      const arrive = t * t * (t - 1) * length;
      result.push(
        x0 + (x1 - x0) * along + start.x * leave + end.x * arrive,
        y0 + (y1 - y0) * along + start.y * leave + end.y * arrive,
      );
    }
  }
  return result;
}
/** Ramer–Douglas–Peucker on a flat `[x0, y0, x1, y1, ...]` array. */
export function simplify(points: number[], tolerance: number): number[] {
  const count = points.length / 2;
  if (count <= 2) return points;
  const keep = new Uint8Array(count);
  keep[0] = keep[count - 1] = 1;
  const stack: [number, number][] = [[0, count - 1]];

  while (stack.length > 0) {
    const [first, last] = stack.pop()!;
    let maxDistance = 0;
    let index = -1;
    for (let i = first + 1; i < last; i++) {
      const d = distanceToSegment(points, i, first, last);
      if (d > maxDistance) {
        maxDistance = d;
        index = i;
      }
    }
    if (index !== -1 && maxDistance > tolerance) {
      keep[index] = 1;
      stack.push([first, index], [index, last]);
    }
  }

  const result: number[] = [];
  for (let i = 0; i < count; i++) {
    if (keep[i]) result.push(points[i * 2], points[i * 2 + 1]);
  }
  return result;
}

function distanceToSegment(p: number[], i: number, a: number, b: number): number {
  const [x, y] = [p[i * 2], p[i * 2 + 1]];
  const [x1, y1, x2, y2] = [p[a * 2], p[a * 2 + 1], p[b * 2], p[b * 2 + 1]];
  const dx = x2 - x1;
  const dy = y2 - y1;
  const lengthSq = dx * dx + dy * dy;
  const t =
    lengthSq === 0 ? 0 : Math.max(0, Math.min(1, ((x - x1) * dx + (y - y1) * dy) / lengthSq));
  return Math.hypot(x - (x1 + t * dx), y - (y1 + t * dy));
}
