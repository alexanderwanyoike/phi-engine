import { Audio } from 'phi-engine/audio';
import { Quaternion, Vector3 } from 'phi-engine/math';
import { Body3D, CharacterBody3D, Physics } from 'phi-engine/physics';
import { Component, type Entity } from 'phi-engine/scene';
import { EFFECT_SOUNDS } from './effectSounds';

/** A barrel that knocks when it hits a wall, the ground or another barrel. */
export class Barrel extends Component {
  /** A slower hit, in metres each second, is silent. */
  public quietSpeed = 1;

  /** A hit at this speed has the full volume of the barrel. */
  public loudSpeed = 6;

  /** The full volume. The hit of a Gloom has the volume 1. */
  public volume = 0.6;

  /** The time after a knock in which the barrel is silent, so a roll does not rattle. */
  public secondsBetweenKnocks = 0.25;

  private body!: Body3D;

  private startPosition = new Vector3();

  private startRotation = Quaternion.Identity;

  private silentSeconds = 0;

  /**
   * The velocity before the physics step. In `onContactEnter()`, the body already has the velocity
   * after the hit.
   */
  private velocity = new Vector3();

  override onStart(): void {
    const body = this.get(Body3D);
    if (!body) throw new Error(`${this.entity.name} needs a body`);
    this.body = body;
    this.startPosition = this.transform3d.position;
    this.startRotation = this.transform3d.rotation;
  }

  /** Puts the barrel back at rest. Physics stops a dynamic body that a script moves. */
  returnToStart(): void {
    this.transform3d.position = this.startPosition;
    this.transform3d.rotation = this.startRotation;
    // The contact with the ground starts again, and `velocity` can still be the one of the roll.
    this.silentSeconds = this.secondsBetweenKnocks;
    Physics.resetPhysicsInterpolation(this.entity);
  }

  override onFixedUpdate(dt: number): void {
    this.velocity = this.body.linearVelocity;
    this.silentSeconds = Math.max(0, this.silentSeconds - dt);
  }

  override onContactEnter(other: Entity): void {
    const barrel = other.getComponent(Barrel);
    if (this.silentSeconds > 0 || barrel?.silentSeconds || other.get(CharacterBody3D)) return;

    const speed = this.velocity.sub(barrel?.velocity ?? Vector3.Zero).length();
    if (speed < this.quietSpeed) return;
    this.silentSeconds = this.secondsBetweenKnocks;
    // Both barrels of a hit get the event, and only the first one of them knocks.
    if (barrel) barrel.silentSeconds = barrel.secondsBetweenKnocks;
    const volume = this.volume * Math.min(1, speed / this.loudSpeed);
    Audio.play(EFFECT_SOUNDS.hit, { bus: 'effects', volume });
  }
}
