import { Vector3 } from 'phi-engine/math';
import { Physics } from 'phi-engine/physics';
import { Camera } from 'phi-engine/render';
import { Component } from 'phi-engine/scene';
import { findComponent } from './findComponent';
import { Warden } from './Warden';

/** Looks down at the warden and follows with a short delay. */
export class FollowCamera extends Component {
  public height = 13;

  public distance = 11;

  public fieldOfView = 38;

  /** How closely the camera follows, from 0 (it does not move) to 1. */
  public follow = 0.6;

  /** How quickly the camera moves. */
  public response = 4;

  private warden!: Warden;

  private target = new Vector3();

  override onStart(): void {
    this.warden = findComponent(this.scene, Warden);
    this.target = this.desiredTarget();
  }

  override onUpdate(dt: number): void {
    this.target = this.target.lerp(this.desiredTarget(), 1 - Math.exp(-this.response * dt));
    const position = this.target.add(new Vector3(0, this.height, this.distance));
    Camera.set3D(position, this.target, { fovDegrees: this.fieldOfView });
  }

  private desiredTarget(): Vector3 {
    // A moving body is drawn between its last two fixed poses, so the camera follows that place.
    const { x, z } =
      Physics.interpolatedPosition(this.warden.entity) ?? this.warden.transform3d.position;
    return new Vector3(x * this.follow, 0, z * this.follow);
  }
}
