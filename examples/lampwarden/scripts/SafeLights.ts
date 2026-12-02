import { Vector2 } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';
import { groundDistance } from './distance';
import { Hearth } from './Hearth';
import { Lamp } from './Lamp';

type SafeLight = Hearth | Lamp;

/** Finds the lights that keep Glooms away. */
export class SafeLights extends Component {
  /** Glooms start to turn this far from the edge of a light. */
  public margin = 0.5;

  private lights: SafeLight[] = [];

  override onStart(): void {
    this.lights = [...this.scene.findAllWith(Hearth), ...this.scene.findAllWith(Lamp)];
  }

  contains(target: Component): boolean {
    return this.lights.some(
      (light) => light.isBurning && groundDistance(light, target) < light.safeRadius,
    );
  }

  /** Changes a direction so that it goes around each light, or out of it. */
  avoid(target: Component, direction: Vector2): Vector2 {
    let result = direction;
    for (const light of this.lights) {
      if (light.isBurning) {
        result = this.avoidLight(light, target, result);
      }
    }
    return result;
  }

  private avoidLight(light: SafeLight, target: Component, direction: Vector2): Vector2 {
    const distance = groundDistance(light, target);
    if (distance >= light.safeRadius + this.margin) return direction;

    const outward = new Vector2(
      target.transform3d.x - light.transform3d.x,
      target.transform3d.z - light.transform3d.z,
    ).normalized();
    const inwardSpeed = -(direction.x * outward.x + direction.y * outward.y);
    const aroundLight = direction.add(outward.scale(Math.max(0, inwardSpeed)));
    return distance < light.safeRadius ? aroundLight.add(outward) : aroundLight;
  }
}
