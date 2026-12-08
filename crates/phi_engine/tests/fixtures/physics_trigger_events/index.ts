import { Component, registerComponents, type Entity } from "phi-engine/scene";

let physicsCalls = 0;

class TriggerProbe extends Component {
  public digit = 0;

  private verifyOther(other: Entity): void {
    if (this.entity.name === "Sensor" ? !other.name.startsWith("Player") : other.name !== "Sensor") {
      throw new Error("A trigger event must give the other entity.");
    }
  }

  override onTriggerEnter(other: Entity): void {
    this.verifyOther(other);
    const witness = this.scene.findByName("Witness");
    if (witness) witness.transform3d.x = witness.transform3d.x * 10 + this.digit;
  }

  override onTriggerExit(other: Entity): void {
    this.verifyOther(other);
    const witness = this.scene.findByName("Witness");
    if (witness) witness.transform3d.y = witness.transform3d.y * 10 + this.digit;
  }
}

class TriggerObserver extends Component {
  override onUpdate(): void {
    this.transform3d.z = physicsCalls;
  }
}

registerComponents({ TriggerProbe, TriggerObserver });

const engine = globalThis as typeof globalThis & { __phiStep?: (payload: string) => string };
const step = engine.__phiStep;
if (step === undefined) throw new Error("The fixture needs the script runtime.");
engine.__phiStep = (payload: string): string => {
  const phase = (JSON.parse(payload) as { phase: string }).phase;
  if (phase === "physics") physicsCalls += 1;
  return step(payload);
};
