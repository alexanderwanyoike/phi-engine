import type { Vector2 } from '../math/Vector2';
import type { ColliderShape2D } from './ColliderShape2D';
import type { ColliderShape3D } from './ColliderShape3D';
import { physicsNumber, physicsVector2, physicsVector3 } from './PhysicsValidation';

function checkCapsule(radius: number, height: number, field: string): void {
  physicsNumber(radius, `${field}.radius`, 'positive');
  physicsNumber(height, `${field}.height`, 'positive');
  if (Math.fround(height) < 2 * Math.fround(radius)) {
    throw new RangeError(
      `${field}.height needs at least twice its radius, such as 2 for radius 1. It got ${height} for radius ${radius}.`,
    );
  }
}

function checkPolygon(points: readonly Readonly<Vector2>[], field: string): void {
  points.forEach((point, index) => physicsVector2(point, `${field}.points[${index}]`, 'finite'));
  const vertices = points.map(({ x, y }) => [Math.fround(x), Math.fround(y)] as const);
  let left = false;
  let right = false;
  const duplicates = vertices.some(([x, y], i) =>
    vertices.slice(0, i).some(([a, b]) => a === x && b === y),
  );
  if (vertices.length >= 3 && !duplicates) {
    // The Rust scene check uses the same edge-side test and f32 vertices.
    for (let i = 0; i < vertices.length; i += 1) {
      const [x, y] = vertices[i];
      const [nextX, nextY] = vertices[(i + 1) % vertices.length];
      for (const [px, py] of vertices) {
        const side = (nextX - x) * (py - y) - (nextY - y) * (px - x);
        left ||= side > 0;
        right ||= side < 0;
      }
    }
    if (left !== right) return;
  }
  throw new RangeError(
    `${field} needs a convex polygon in boundary order, such as [[0,0],[1,0],[0,1]]. It got ${JSON.stringify(vertices)}.`,
  );
}

export function checkShape2D(shape: ColliderShape2D): void {
  const field = 'Collider2D.shape';
  const { kind } = shape;
  switch (kind) {
    case 'rectangle':
      physicsVector2(shape.halfExtents, `${field}.rectangle.halfExtents`, 'positive');
      break;
    case 'circle':
      physicsNumber(shape.radius, `${field}.circle.radius`, 'positive');
      break;
    case 'capsule':
      checkCapsule(shape.radius, shape.height, `${field}.capsule`);
      break;
    case 'polygon':
      checkPolygon(shape.points, `${field}.polygon`);
      break;
    default:
      throw new RangeError(
        `${field} needs a 2D shape, such as { kind: "circle", radius: 0.5 }. It got kind ${String(kind)}.`,
      );
  }
}

export function checkShape3D(shape: ColliderShape3D): void {
  const field = 'Collider3D.shape';
  const { kind } = shape;
  switch (kind) {
    case 'box':
      physicsVector3(shape.halfExtents, `${field}.box.halfExtents`, 'positive');
      break;
    case 'sphere':
      physicsNumber(shape.radius, `${field}.sphere.radius`, 'positive');
      break;
    case 'capsule':
      checkCapsule(shape.radius, shape.height, `${field}.capsule`);
      break;
    case 'cylinder':
      physicsNumber(shape.radius, `${field}.cylinder.radius`, 'positive');
      physicsNumber(shape.height, `${field}.cylinder.height`, 'positive');
      break;
    default:
      throw new RangeError(
        `${field} needs a 3D shape, such as { kind: "sphere", radius: 0.5 }. It got kind ${String(kind)}.`,
      );
  }
}
