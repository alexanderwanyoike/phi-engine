import { Audio } from 'phi-engine/audio';
import { Time } from 'phi-engine/game';
import { Input } from 'phi-engine/input';
import { Euler, Vector2, Vector3 } from 'phi-engine/math';
import { CharacterBody3D } from 'phi-engine/physics';
import { Component, type Entity } from 'phi-engine/scene';
import { EFFECT_SOUNDS } from './effectSounds';
import { groundDistance } from './distance';
import { findComponent } from './findComponent';
import { GRAVITY } from './gravity';
import { Lantern } from './Lantern';
import { PlayState } from './PlayState';
import { PULSES } from './pulses';
import { pushBodies } from './pushBodies';
import { SafeLights } from './SafeLights';
import { Warden } from './Warden';

/** Half the height of a Gloom. */
export const GLOOM_HALF_HEIGHT = 0.75;

/** Hunts the warden in the dark and takes lantern oil. */
export class Gloom extends Component {
  /** The gate sets the speed for each night. */
  public speed = 0;

  public sight = 8;

  public reach = 1;

  public oilTaken = 12;

  public knockback = 9;

  public secondsToRest = 2.6;

  /** The force on a barrel in the way, in newtons. */
  public pushForce = 250;

  private home = new Vector2();

  private restSeconds = 0;

  /** The child with the mesh, which bobs. The root stays at its height for the physics. */
  private figure!: Entity;

  private character!: CharacterBody3D;

  private safeLights!: SafeLights;

  private warden!: Warden;

  private lantern!: Lantern;

  private playState!: PlayState;

  override onStart(): void {
    this.home = new Vector2(this.transform3d.x, this.transform3d.z);
    const figure = this.entity.findChild(`${this.entity.name}Body`);
    if (!figure) throw new Error(`${this.entity.name} needs a child named ${this.entity.name}Body`);
    this.figure = figure;
    const character = this.get(CharacterBody3D);
    if (!character) throw new Error(`${this.entity.name} needs a character body`);
    this.character = character;
    this.safeLights = findComponent(this.scene, SafeLights);
    this.warden = findComponent(this.scene, Warden);
    this.lantern = findComponent(this.scene, Lantern);
    this.playState = findComponent(this.scene, PlayState);
  }

  override onFixedUpdate(dt: number): void {
    if (!this.playState.isActive) return;

    this.restSeconds = Math.max(0, this.restSeconds - dt);
    this.move(this.safeLights.avoid(this, this.chooseDirection()), dt);

    if (this.restSeconds === 0 && this.canReachWarden()) {
      this.attack();
    }
  }

  override onUpdate(_dt: number): void {
    this.figure.transform3d.y = Math.sin(Time.elapsed * 3 + this.home.x) * 0.08;
  }

  private chooseDirection(): Vector2 {
    const toWarden = this.directionTo(this.warden.transform3d.x, this.warden.transform3d.z);
    if (this.restSeconds > 0) return toWarden.scale(-0.6);
    if (groundDistance(this, this.warden) <= this.sight) return toWarden;
    return this.directionTo(this.home.x, this.home.y);
  }

  private directionTo(x: number, z: number): Vector2 {
    const offset = new Vector2(x - this.transform3d.x, z - this.transform3d.z);
    return offset.length() > 0.2 ? offset.normalized() : new Vector2();
  }

  private move(direction: Vector2, dt: number): void {
    const fall = this.character.velocity.y - GRAVITY * dt;
    this.character.velocity = new Vector3(direction.x * this.speed, fall, direction.y * this.speed);
    this.character.moveAndSlide();
    pushBodies(this.character, this.pushForce, dt);
    if (direction.lengthSquared() > 0.01) {
      this.transform3d.setEuler(new Euler(0, Math.atan2(direction.x, direction.y), 0));
    }
  }

  private canReachWarden(): boolean {
    return (
      groundDistance(this, this.warden) <= this.reach && !this.safeLights.contains(this.warden)
    );
  }

  private attack(): void {
    const push = this.directionTo(this.warden.transform3d.x, this.warden.transform3d.z);
    this.warden.push(push.scale(this.knockback));
    this.lantern.use(this.oilTaken);
    this.restSeconds = this.secondsToRest;
    // #region gloom-hit
    Audio.play(EFFECT_SOUNDS.hit, { bus: 'effects' });
    Input.vibrate(PULSES.gloomHit);
    // #endregion gloom-hit
  }
}
