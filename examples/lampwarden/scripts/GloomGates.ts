import { Color, Component, type Entity } from "../../../sdk";
import { AttachedPart } from "./AttachedPart";
import { Gloom } from "./Gloom";

const BODY = new Color(0.035, 0.045, 0.055);
const EYE = new Color(0.62, 0.74, 0.7);

/** Adds Glooms at the entities with the "gate" tag, and removes them. */
export class GloomGates extends Component {
  private parts: Entity[] = [];

  add(count: number, speed: number): void {
    const gates = this.scene.findByTag("gate");
    if (gates.length < count) {
      throw new Error(`The scene needs ${count} entities with the "gate" tag`);
    }
    gates.slice(0, count).forEach((gate, index) => this.addGloom(`Gloom${index + 1}`, gate, speed));
  }

  removeAll(): void {
    this.parts.forEach((part) => part.destroy());
    this.parts = [];
  }

  private addGloom(name: string, gate: Entity, speed: number): void {
    const { x, z } = gate.transform3d;
    const body = this.scene.spawn({
      name,
      tag: "gloom",
      transform3d: { x, y: 0.62, z, scaleX: 0.9, scaleY: 1.1, scaleZ: 0.9 },
      mesh3d: { shape: "sphere", albedo: BODY, metallic: 0, roughness: 0.85 },
      components: [{ type: Gloom, props: { speed } }],
    });
    this.parts.push(body, this.addEye(name, -0.16), this.addEye(name, 0.16));
  }

  private addEye(ownerName: string, offsetX: number): Entity {
    return this.scene.spawn({
      name: `${ownerName}Eye`,
      transform3d: { scaleX: 0.11, scaleY: 0.16, scaleZ: 0.08 },
      mesh3d: { shape: "sphere", albedo: EYE, emissive: EYE, emissiveStrength: 1.3 },
      components: [
        { type: AttachedPart, props: { ownerName, offsetX, offsetY: 0.16, offsetZ: 0.4 } },
      ],
    });
  }
}
