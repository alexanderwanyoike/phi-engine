import { Assets } from 'phi-engine/assets';
import { Audio } from 'phi-engine/audio';
import { Component } from 'phi-engine/scene';
import { Barrel } from './Barrel';
import { EFFECT_SOUNDS } from './effectSounds';
import { findComponent } from './findComponent';
import { GloomGates } from './GloomGates';
import { Lamp } from './Lamp';
import { Lantern } from './Lantern';
import { playMusic, THEME } from './music';
import { PlayState } from './PlayState';
import { Warden } from './Warden';

export type NightPhase = 'play' | 'dawn' | 'lost' | 'won';

/** Starts each night and finds out if the player wins or loses it. */
export class Night extends Component {
  public nights = 3;

  public glooms = 3;

  public extraGloomsEachNight = 1;

  public gloomSpeed = 2.2;

  public extraSpeedEachNight = 0.3;

  public burnSeconds = 60;

  public fewerBurnSecondsEachNight = 6;

  private currentNight = 1;

  private currentPhase: NightPhase = 'play';

  /** The night that starts in the next fixed update. The first night starts in the first one. */
  private nextNight: number | null = 1;

  private playState!: PlayState;

  private gates!: GloomGates;

  private warden!: Warden;

  private lantern!: Lantern;

  private lamps: Lamp[] = [];

  private barrels: Barrel[] = [];

  get number(): number {
    return this.currentNight;
  }

  get phase(): NightPhase {
    return this.currentPhase;
  }

  /** The number of lamps that must burn for the dawn. */
  get lampCount(): number {
    return this.lamps.length;
  }

  override onStart(): void {
    Assets.preload(Object.values(EFFECT_SOUNDS));
    playMusic(THEME);
    this.playState = findComponent(this.scene, PlayState);
    this.gates = findComponent(this.scene, GloomGates);
    this.warden = findComponent(this.scene, Warden);
    this.lantern = findComponent(this.scene, Lantern);
    this.lamps = this.scene.findAllWith(Lamp);
    this.barrels = this.scene.findAllWith(Barrel);
  }

  /** Starts the night, such as the same night after a loss, in the next fixed update. */
  start(number: number): void {
    this.nextNight = number;
  }

  override onFixedUpdate(): void {
    if (this.nextNight !== null) {
      this.startNight(this.nextNight);
      this.nextNight = null;
    }
    if (this.currentPhase === 'play') this.checkResult();
  }

  private startNight(number: number): void {
    const extraNights = number - 1;
    this.currentNight = number;
    this.enter('play');
    this.warden.returnToStart();
    this.barrels.forEach((barrel) => barrel.returnToStart());
    this.lantern.refill(this.lantern.capacity);
    this.lamps.forEach((lamp) => {
      lamp.reset(this.burnSeconds - extraNights * this.fewerBurnSecondsEachNight);
    });
    this.gates.removeAll();
    this.gates.add(
      this.glooms + extraNights * this.extraGloomsEachNight,
      this.gloomSpeed + extraNights * this.extraSpeedEachNight,
    );
  }

  private checkResult(): void {
    if (this.lantern.level === 0) {
      this.enter('lost');
      Audio.play(EFFECT_SOUNDS.explosion, { bus: 'effects' });
    } else if (this.lamps.every((lamp) => lamp.isBurning)) {
      this.enter(this.currentNight === this.nights ? 'won' : 'dawn');
      this.gates.removeAll();
      Audio.play(EFFECT_SOUNDS.levelUp, { bus: 'effects' });
    }
  }

  private enter(phase: NightPhase): void {
    this.currentPhase = phase;
    this.playState.isActive = phase === 'play';
  }
}
