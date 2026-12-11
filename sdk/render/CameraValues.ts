import { Color } from '../math/Color';
import { Vector3 } from '../math/Vector3';
import type { ViewLayerSelection } from './ViewLayerSelection';

export function cameraNumber(property: string, value: number, example = 0.5): number {
  if (!Number.isFinite(value) || !Number.isFinite(Math.fround(value))) {
    throw new RangeError(`${property} needs a finite number, such as ${example}. It got ${value}.`);
  }
  return value;
}

export function positiveCameraNumber(property: string, value: number, example: number): number {
  if (!Number.isFinite(value) || !Number.isFinite(Math.fround(value)) || Math.fround(value) <= 0) {
    throw new RangeError(
      `${property} needs a distance above 0, such as ${example}. It got ${value}.`,
    );
  }
  return value;
}

export function cameraFov(property: string, value: number): number {
  const rounded = Math.fround(value);
  if (!Number.isFinite(value) || !(rounded > 0 && rounded < 180)) {
    throw new RangeError(
      `${property} needs an angle between 0 and 180, such as 50. It got ${value}.`,
    );
  }
  return value;
}

export function cameraName(property: string, value: unknown, example: string): void {
  if (typeof value !== 'string' || value.length === 0) {
    throw new Error(
      `${property} needs a project name, such as ${example}. It got ${JSON.stringify(value)}.`,
    );
  }
}

function nameList(value: unknown): boolean {
  return (
    Array.isArray(value) &&
    value.every((name: unknown) => typeof name === 'string' && name.length > 0)
  );
}

export function cameraLayers(property: string, value: ViewLayerSelection): ViewLayerSelection {
  if (value === 'all') return value;
  if (!nameList(value)) {
    throw new Error(
      `${property} needs all or a list of layer names, such as ['default']. It got ${JSON.stringify(value)}.`,
    );
  }
  return Object.freeze([...value]);
}

export function cameraColor(property: string, value: Color): Color {
  if (!(value instanceof Color)) {
    throw new Error(
      `${property} needs a Color, such as Color.White. It got ${JSON.stringify(value)}.`,
    );
  }
  for (const channel of ['r', 'g', 'b', 'a'] as const)
    cameraNumber(`${property}.${channel}`, value[channel], 1);
  return value.clone();
}

export function cameraVector(property: string, value: Vector3): Vector3 {
  if (!(value instanceof Vector3)) {
    throw new Error(
      `${property} needs a Vector3, such as Vector3.Zero. It got ${JSON.stringify(value)}.`,
    );
  }
  for (const axis of ['x', 'y', 'z'] as const) cameraNumber(`${property}.${axis}`, value[axis], 0);
  return value.clone();
}
