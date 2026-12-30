import { Vector3 } from 'phi-engine/math';
import { Physics } from 'phi-engine/physics';
import { Component, registerComponents, type Entity } from 'phi-engine/scene';

/** Puts the enters, the exits and the entities that touch now into the position of its witness. */
class TouchCounter extends Component {
  public witness = '';

  private enters = 0;

  private exits = 0;

  private readonly touching = new Set<Entity>();

  override onContactEnter(other: Entity): void {
    this.enters += 1;
    this.touching.add(other);
  }

  override onContactExit(other: Entity): void {
    this.exits += 1;
    this.touching.delete(other);
  }

  override onUpdate(): void {
    for (const other of this.touching) {
      // A destroyed entity gives no exit.
      if (!other.isAlive) this.touching.delete(other);
    }
    const witness = this.scene.findByName(this.witness);
    if (!witness) throw new Error(`Expected the witness ${this.witness}.`);
    witness.transform3d.position = new Vector3(this.enters, this.exits, this.touching.size);
  }
}

/** Breaks when it touches something. */
class Bottle extends Component {
  override onContactEnter(): void {
    this.entity.destroy();
  }
}

/** Jumps one time, from its sleep. */
class LateJump extends Component {
  private step = 0;

  override onFixedUpdate(): void {
    this.step += 1;
    if (this.step === 180) Physics.applyImpulse(this.entity, new Vector3(0, 3, 0));
  }
}

registerComponents({ TouchCounter, Bottle, LateJump });
