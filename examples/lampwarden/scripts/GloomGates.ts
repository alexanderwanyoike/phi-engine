import { Color } from 'phi-engine/math';
import { Component, type Entity, type EntityBlueprint } from 'phi-engine/scene';
import { AttachedPart } from './AttachedPart';
import { GLOOM_HEIGHT, Gloom } from './Gloom';

const BODY = new Color(0.04, 0.055, 0.062);
const HOOD = new Color(0.065, 0.085, 0.09);
const EYE = new Color(0.66, 0.86, 0.78);
const SHADE = new Color(0.022, 0.024, 0.027);

interface Offset {
  offsetX: number;
  offsetY: number;
  offsetZ: number;
}

/** Adds Glooms at the entities with the "gate" tag, and removes them. */
export class GloomGates extends Component {
  private parts: Entity[] = [];

  add(count: number, speed: number): void {
    const gates = this.scene.findByTag('gate');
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
      tag: 'gloom',
      transform3d: { x, y: GLOOM_HEIGHT, z, scaleX: 0.95, scaleY: 1.15, scaleZ: 0.95 },
      mesh3d: { shape: 'sphere', albedo: BODY, metallic: 0, roughness: 0.9 },
    });
    body.addComponent(Gloom, { speed });
    this.parts.push(body);

    this.addPart(
      name,
      'Hood',
      { offsetX: 0, offsetY: 0.62, offsetZ: -0.06 },
      {
        transform3d: { scaleX: 0.9, scaleY: 0.95, scaleZ: 0.9 },
        mesh3d: { shape: 'pyramid', albedo: HOOD, metallic: 0, roughness: 0.95 },
      },
    );
    this.addPart(
      name,
      'Robe',
      { offsetX: 0, offsetY: -0.26, offsetZ: 0 },
      {
        transform3d: { scaleX: 1.15, scaleY: 0.85, scaleZ: 1.15 },
        mesh3d: { shape: 'pyramid', albedo: HOOD, metallic: 0, roughness: 0.95 },
      },
    );
    this.addPart(
      name,
      'Shade',
      { offsetX: 0, offsetY: -0.7, offsetZ: 0 },
      {
        transform3d: { scaleX: 1.2, scaleY: 0.02, scaleZ: 1.2 },
        mesh3d: { shape: 'cylinder', albedo: SHADE, metallic: 0, roughness: 1 },
      },
    );
    for (const offsetX of [-0.18, 0.18]) {
      this.addPart(
        name,
        'Eye',
        { offsetX, offsetY: 0.2, offsetZ: 0.42 },
        {
          transform3d: { scaleX: 0.15, scaleY: 0.22, scaleZ: 0.1 },
          mesh3d: { shape: 'sphere', albedo: EYE, emissive: EYE, emissiveStrength: 1.8 },
        },
      );
    }
  }

  private addPart(ownerName: string, part: string, offset: Offset, look: EntityBlueprint): void {
    const entity = this.scene.spawn({ name: `${ownerName}${part}`, ...look });
    entity.addComponent(AttachedPart, { ownerName, ...offset });
    this.parts.push(entity);
  }
}
