import { Vector2, Vector3 } from 'phi-engine/math';
import { Physics, Physics2D } from 'phi-engine/physics';
import { Component, registerComponents } from 'phi-engine/scene';

function answer(query: () => object | null): string {
  try {
    return query() ? 'a hit' : 'nothing';
  } catch (error) {
    return error instanceof Error ? error.message : String(error);
  }
}

class QueryBothProbe extends Component {
  override onUpdate(): void {
    const flat = answer(() => Physics2D.intersectRay(Vector2.Zero, Vector2.Right, 1));
    const deep = answer(() => Physics.intersectRay(Vector3.Zero, Vector3.Up, 1));
    throw new Error(`2D: ${flat} 3D: ${deep}`);
  }
}

registerComponents({ QueryBothProbe });
