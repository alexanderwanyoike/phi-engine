import { Audio } from 'phi-engine/audio';
import { Input, Press } from 'phi-engine/input';
import { Particles } from 'phi-engine/particles';
import { Component, Mesh3D, PointLight } from 'phi-engine/scene';
import { EFFECT_SOUNDS } from './effectSounds';
import { groundDistance } from './distance';
import { findComponent } from './findComponent';
import { Lantern } from './Lantern';
import { PlayState } from './PlayState';
import { Warden } from './Warden';

const LampSparks = Particles.of('assets/effects/lamp-sparks.vfx');

/** A lamp that the warden lights with oil. It burns for a limited time. */
export class Lamp extends Component {
  public secondsToLight = 1.1;

  public oilToLight = 12;

  public reach = 1.9;

  public safeRadius = 3.8;

  public brightness = 16;

  public glow = 1.6;

  /** The night sets this with reset(). */
  private burnSeconds = 0;

  private secondsLeft = 0;

  private lightingSeconds = 0;

  private warden!: Warden;

  private lantern!: Lantern;

  private playState!: PlayState;

  get isBurning(): boolean {
    return this.secondsLeft > 0;
  }

  /** True while the warden can give the lamp oil. It can also refill a lamp that burns. */
  get canBeLit(): boolean {
    return (
      this.playState.isActive &&
      this.lantern.level > 0 &&
      this.secondsLeft < this.burnSeconds * 0.9 &&
      groundDistance(this, this.warden) <= this.reach
    );
  }

  /** How much of the light action the player held, from 0 to 1. */
  get lightingProgress(): number {
    return this.lightingSeconds / this.secondsToLight;
  }

  /** Puts the lamp out and sets how long it can burn. */
  reset(burnSeconds: number): void {
    this.burnSeconds = burnSeconds;
    this.secondsLeft = 0;
    this.lightingSeconds = 0;
  }

  override onStart(): void {
    this.warden = findComponent(this.scene, Warden);
    this.lantern = findComponent(this.scene, Lantern);
    this.playState = findComponent(this.scene, PlayState);
  }

  override onFixedUpdate(dt: number): void {
    if (!this.playState.isActive) return;

    this.burn(dt);
    if (this.canBeLit && Input.action('light', Press.IsDown)) {
      this.addOil(dt);
    } else {
      this.lightingSeconds = 0;
    }
  }

  override onUpdate(_dt: number): void {
    const strength = this.isBurning ? 0.35 + 0.65 * (this.secondsLeft / this.burnSeconds) : 0;
    const light = this.get(PointLight);
    if (light) light.intensity = this.brightness * strength;
    const mesh = this.get(Mesh3D);
    if (mesh) mesh.emissiveStrength = this.glow * strength;
    const sparks = this.get(LampSparks);
    if (sparks && sparks.playing !== this.isBurning) {
      if (this.isBurning) sparks.play();
      else sparks.stop();
    }
  }

  private burn(dt: number): void {
    if (!this.isBurning) return;
    this.secondsLeft = Math.max(0, this.secondsLeft - dt);
    if (!this.isBurning) Audio.play(EFFECT_SOUNDS.dash, { bus: 'effects' });
  }

  private addOil(dt: number): void {
    this.lantern.use((this.oilToLight / this.secondsToLight) * dt);
    this.lightingSeconds += dt;
    if (this.lightingSeconds >= this.secondsToLight) {
      this.lightingSeconds = 0;
      this.secondsLeft = this.burnSeconds;
      Audio.play(EFFECT_SOUNDS.pickup, { bus: 'effects' });
      this.get(LampSparks)?.emitter('embers').burst(16);
    }
  }
}
