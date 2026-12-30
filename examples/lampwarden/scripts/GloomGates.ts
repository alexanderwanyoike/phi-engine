import { Color, Vector3 } from 'phi-engine/math';
import { Component, type Entity, type Mesh3DOptions } from 'phi-engine/scene';
import { GLOOM_HALF_HEIGHT, Gloom } from './Gloom';

const BODY = new Color(0.04, 0.055, 0.062);
const HOOD = new Color(0.065, 0.085, 0.09);
const EYE = new Color(0.66, 0.86, 0.78);
const SHADE = new Color(0.022, 0.024, 0.027);
const BODY_SCALE = new Vector3(0.95, 1.15, 0.95);
const GLOOM_RADIUS = 0.45;
/** The gap that a Gloom keeps to the ground, so a Gloom starts this much above the ground. */
const SAFE_MARGIN = 0.01;

/** A part of a Gloom. The offset turns with the Gloom. Offset and scale use world units. */
interface Part {
  name: string;
  offset: Vector3;
  scale: Vector3;
  mesh3d: Mesh3DOptions;
}

const eye = (x: number): Part => ({
  name: 'Eye',
  offset: new Vector3(x, 0.2, 0.42),
  scale: new Vector3(0.15, 0.22, 0.1),
  mesh3d: { shape: 'sphere', albedo: EYE, emissive: EYE, emissiveStrength: 1.8 },
});

const PARTS: readonly Part[] = [
  {
    name: 'Hood',
    offset: new Vector3(0, 0.62, -0.06),
    scale: new Vector3(0.9, 0.95, 0.9),
    mesh3d: { shape: 'pyramid', albedo: HOOD, metallic: 0, roughness: 0.95 },
  },
  {
    name: 'Robe',
    offset: new Vector3(0, -0.26, 0),
    scale: new Vector3(1.15, 0.85, 1.15),
    mesh3d: { shape: 'pyramid', albedo: HOOD, metallic: 0, roughness: 0.95 },
  },
  {
    name: 'Shade',
    offset: new Vector3(0, -0.7, 0),
    scale: new Vector3(1.2, 0.02, 1.2),
    mesh3d: { shape: 'cylinder', albedo: SHADE, metallic: 0, roughness: 1 },
  },
  eye(-0.18),
  eye(0.18),
];

/** A part is a child of the scaled body, so its local values take out the body scale. */
const inBody = ({ x, y, z }: Vector3): Vector3 =>
  new Vector3(x / BODY_SCALE.x, y / BODY_SCALE.y, z / BODY_SCALE.z);

/** Adds Glooms at the entities with the "gate" tag, and removes them. */
export class GloomGates extends Component {
  private glooms: Entity[] = [];

  add(count: number, speed: number): void {
    const gates = this.scene.findByTag('gate');
    if (gates.length < count) {
      throw new Error(`The scene needs ${count} entities with the "gate" tag`);
    }
    gates.slice(0, count).forEach((gate, index) => this.addGloom(`Gloom${index + 1}`, gate, speed));
  }

  /** A Gloom removes its parts with it. */
  removeAll(): void {
    this.glooms.forEach((gloom) => gloom.destroy());
    this.glooms = [];
  }

  private addGloom(name: string, gate: Entity, speed: number): void {
    const { x, z } = gate.transform3d;
    const gloom = this.scene.spawn({
      name,
      tag: 'gloom',
      transform3d: { x, y: GLOOM_HALF_HEIGHT + SAFE_MARGIN, z },
      characterBody: { maxStepHeight: 0, floorSnapLength: 0, safeMargin: SAFE_MARGIN },
      // The shape reaches the ground, so a Gloom cannot pass over the low base of a lamp.
      collider3d: {
        shape: { kind: 'cylinder', radius: GLOOM_RADIUS, height: 2 * GLOOM_HALF_HEIGHT },
        layers: ['gloom'],
        mask: ['obstacle', 'ground'],
      },
      children: [
        {
          name: `${name}Body`,
          transform3d: { scale: BODY_SCALE },
          mesh3d: { shape: 'sphere', albedo: BODY, metallic: 0, roughness: 0.9 },
          children: PARTS.map((part) => ({
            name: `${name}${part.name}`,
            transform3d: { position: inBody(part.offset), scale: inBody(part.scale) },
            mesh3d: part.mesh3d,
          })),
        },
      ],
    });
    gloom.addComponent(Gloom, { speed });
    this.glooms.push(gloom);
  }
}
