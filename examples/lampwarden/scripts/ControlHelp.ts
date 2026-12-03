import { Game } from 'phi-engine/game';
import { Input } from 'phi-engine/input';
import { Component } from 'phi-engine/scene';
import { Column, Layer, Text, Theme } from 'phi-engine/ui';
import { controlsFor } from './deviceControls';
import { findComponent } from './findComponent';
import { PlayState } from './PlayState';

/** Names the controls of the device that the player used last, while the player plays. */
export class ControlHelp extends Component {
  /** It hides while the game is paused, so it needs updates in the pause. */
  static override runsWhenPaused = true;

  private playState!: PlayState;

  private layer!: Layer;

  private help!: Text;

  override onStart(): void {
    this.playState = findComponent(this.scene, PlayState);
    this.help = new Text('');
    this.layer = this.ui.add(
      new Layer({ anchor: 'top-right' }, [
        new Column({ padding: 16, background: Theme.panel }, [this.help]),
      ]),
    );
  }

  override onUpdate(): void {
    this.layer.visible = this.playState.isActive && !Game.paused;
    const { move, sprint, light, pause } = controlsFor(Input.lastDevice);
    this.help.text = [
      `Move: ${move}`,
      `Sprint: hold ${sprint}`,
      `Light a lamp: hold ${light}`,
      `Pause: ${pause}`,
    ].join('\n');
  }
}
