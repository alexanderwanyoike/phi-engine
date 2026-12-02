import { Audio } from 'phi-engine/audio';
import { Input } from 'phi-engine/input';
import { Component } from 'phi-engine/scene';
import { findComponent } from './findComponent';
import { GloomGates } from './GloomGates';
import { Lamp } from './Lamp';
import { Lantern } from './Lantern';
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

  public secondsOfDawn = 4;

  public secondsBeforeRestart = 1;

  private currentNight = 1;

  private currentPhase: NightPhase = 'play';

  private secondsInPhase = 0;

  private hasStarted = false;

  private hasReleasedLight = false;

  private playState!: PlayState;

  private gates!: GloomGates;

  private warden!: Warden;

  private lantern!: Lantern;

  private lamps: Lamp[] = [];

  get number(): number {
    return this.currentNight;
  }

  get phase(): NightPhase {
    return this.currentPhase;
  }

  override onStart(): void {
    this.playState = findComponent(this.scene, PlayState);
    this.gates = findComponent(this.scene, GloomGates);
    this.warden = findComponent(this.scene, Warden);
    this.lantern = findComponent(this.scene, Lantern);
    this.lamps = this.scene.findAllWith(Lamp);
  }

  override onFixedUpdate(dt: number): void {
    // The first Glooms are added here, not in onStart(). An entity that onStart() adds can get an
    // update before its own onStart(), and the Glooms need their onStart() first.
    if (!this.hasStarted) {
      this.hasStarted = true;
      this.startNight(1);
    }
    this.secondsInPhase += dt;

    switch (this.currentPhase) {
      case 'play':
        this.checkResult();
        break;
      case 'dawn':
        if (this.secondsInPhase >= this.secondsOfDawn) this.startNight(this.currentNight + 1);
        break;
      case 'lost':
        if (this.playerStartsAgain()) this.startNight(this.currentNight);
        break;
      case 'won':
        if (this.playerStartsAgain()) this.startNight(1);
        break;
    }
  }

  private startNight(number: number): void {
    const extraNights = number - 1;
    this.currentNight = number;
    this.enter('play');
    this.warden.returnToStart();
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
      Audio.play('explosion');
    } else if (this.lamps.every((lamp) => lamp.isBurning)) {
      this.enter(this.currentNight === this.nights ? 'won' : 'dawn');
      this.gates.removeAll();
      Audio.play('level_up');
    }
  }

  private enter(phase: NightPhase): void {
    this.currentPhase = phase;
    this.secondsInPhase = 0;
    this.hasReleasedLight = false;
    this.playState.isActive = phase === 'play';
  }

  /** The player must release the action first, because they can hold it when the night ends. */
  private playerStartsAgain(): boolean {
    const isHeld = Input.action('light');
    if (!isHeld) this.hasReleasedLight = true;
    return isHeld && this.hasReleasedLight && this.secondsInPhase >= this.secondsBeforeRestart;
  }
}
