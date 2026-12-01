import { Color, Component } from "../../../sdk";
import { AttachedPart } from "./AttachedPart";
import { Gloom } from "./Gloom";

const GLOOM_BODY = new Color(0.035, 0.045, 0.055);
const GLOOM_EYE = new Color(0.62, 0.74, 0.7);

/** Brings the Glooms into the courtyard through the entities with the "gate" tag. */
export class Night extends Component {
  public glooms = 3;

  private hasStarted = false;

  override onFixedUpdate(_dt: number): void {
    if (this.hasStarted) return;
    this.hasStarted = true;
    for (let index = 0; index < this.glooms; index += 1) {
      this.addGloom(index);
    }
  }

  private addGloom(index: number): void {
    const gates = this.scene.findByTag("gate");
    const gate = gates[index % gates.length];
    if (!gate) throw new Error('The scene needs an entity with the "gate" tag');

    const name = `Gloom${index + 1}`;
    this.scene.spawn({
      name,
      tag: "gloom",
      transform3d: { x: gate.transform3d.x, y: 0.62, z: gate.transform3d.z, scaleX: 0.9, scaleY: 1.1, scaleZ: 0.9 },
      mesh3d: { shape: "sphere", albedo: GLOOM_BODY, metallic: 0, roughness: 0.85 },
      components: [{ type: Gloom }],
    });
    for (const side of [-1, 1]) {
      this.scene.spawn({
        name: `${name}Eye`,
        transform3d: { scaleX: 0.11, scaleY: 0.16, scaleZ: 0.08 },
        mesh3d: { shape: "sphere", albedo: GLOOM_EYE, emissive: GLOOM_EYE, emissiveStrength: 1.3 },
        components: [
          {
            type: AttachedPart,
            props: { ownerName: name, offsetX: side * 0.16, offsetY: 0.16, offsetZ: 0.4 },
          },
        ],
      });
    }
  }
}
