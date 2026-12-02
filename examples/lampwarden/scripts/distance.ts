import type { Component } from 'phi-engine/scene';

/** Returns the distance along the ground between two components. */
export function groundDistance(a: Component, b: Component): number {
  return Math.hypot(a.transform3d.x - b.transform3d.x, a.transform3d.z - b.transform3d.z);
}
