import type { Entity, EntityBlueprint } from 'phi-engine/scene';

export function changeTree(child: Entity, parent: Entity): EntityBlueprint {
  child.setParent(parent);
  child.setParent(null, { keepWorldTransform: false });
  return { parent, children: [{ name: 'child', transform2d: { x: 2 } }] };
}
