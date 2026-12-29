import { Collider2D, Collider3D } from "phi-engine/physics";
import { Component, registerComponents, type Entity } from "phi-engine/scene";

let physicsCalls = 0;

class TriggerProbe extends Component {
  public digit = 0;
  public destroyOtherOnEnter = false;
  public destroyOtherOnExit = false;
  /** A pending setParent makes the destroy wait for the tree commands at the end of the step. */
  public deferDestroy = false;
  /** Destroys the parent of the other entity in place of the other entity. */
  public destroyParent = false;

  private verifyOther(other: Entity): void {
    if (
      this.entity.name.startsWith("Sensor")
        ? !other.name.startsWith("Player")
        : !other.name.startsWith("Sensor")
    ) {
      throw new Error("A trigger event must give the other entity.");
    }
  }

  override onTriggerEnter(other: Entity): void {
    this.verifyOther(other);
    const witness = this.scene.findByName("Witness");
    if (witness) {
      witness.transform3d.x = witness.transform3d.x * 10 + this.digit;
      witness.transform3d.scaleX = witness.transform3d.scaleX * 10 + this.digit;
    }
    if (this.destroyOtherOnEnter) this.destroyOther(other);
  }

  override onTriggerExit(other: Entity): void {
    this.verifyOther(other);
    const witness = this.scene.findByName("Witness");
    if (witness) {
      witness.transform3d.y = witness.transform3d.y * 10 + this.digit;
      witness.transform3d.scaleX = witness.transform3d.scaleX * 10 + this.digit + 4;
    }
    if (this.destroyOtherOnExit) this.destroyOther(other);
  }

  private destroyOther(other: Entity): void {
    const target = this.destroyParent ? other.parent : other;
    if (!target) throw new Error("The other entity has no parent.");
    if (this.deferDestroy) target.setParent(null);
    target.destroy();
  }
}

class TriggerObserver extends Component {
  override onUpdate(): void {
    this.transform3d.z = physicsCalls;
  }
}

class InvalidLayerSync extends Component {
  override onStart(): void {
    const collider = this.get(Collider3D);
    if (collider) collider.layers.push("unlisted");
  }
}

class InvalidLayerCollection extends Component {
  public dimension = 3;
  public field = "layers";
  public malformed = "null";

  override onStart(): void {
    const collider = this.dimension === 3 ? this.get(Collider3D) : this.get(Collider2D);
    if (!collider) throw new Error("The probe needs a collider.");
    const value = this.malformed === "null" ? null : this.malformed === "undefined" ? undefined : "player";
    Object.assign(collider, { [this.field]: value });
  }
}

/** Destroys the Player in the first fixed update, and then makes that phase fail. */
class FailedDestroyer extends Component {
  private failed = false;

  override onFixedUpdate(): void {
    if (this.failed) return;
    this.failed = true;
    this.scene.findByName("Player")?.destroy();
    throw new Error("Expected failed phase.");
  }
}

registerComponents({
  TriggerProbe,
  TriggerObserver,
  InvalidLayerSync,
  InvalidLayerCollection,
  FailedDestroyer,
});

const engine = globalThis as typeof globalThis & { __phiStep?: (payload: string) => string };
const step = engine.__phiStep;
if (step === undefined) throw new Error("The fixture needs the script runtime.");
engine.__phiStep = (payload: string): string => {
  const phase = (JSON.parse(payload) as { phase: string }).phase;
  if (phase === "physics") physicsCalls += 1;
  return step(payload);
};
