import { Game } from 'phi-engine/game';
import { Input } from 'phi-engine/input';
import { Component } from 'phi-engine/scene';
import { Bar, Column, Layer, Text, Theme } from 'phi-engine/ui';
import { controlsFor } from './deviceControls';
import { Lamp } from './Lamp';

/** Tells the player how to light the lamp in reach, and fills a bar while they hold the button. */
export class LightPrompt extends Component {
  /** It hides while the game is paused, so it needs updates in the pause. */
  static override runsWhenPaused = true;

  private lamps: Lamp[] = [];

  private layer!: Layer;

  private text!: Text;

  private progress!: Bar;

  override onStart(): void {
    this.lamps = this.scene.findAllWith(Lamp);
    this.text = new Text('');
    this.progress = new Bar({ value: 0 });
    this.layer = this.ui.add(
      new Layer({ anchor: 'bottom', visible: false }, [
        new Column({ padding: 16, gap: 12, align: 'center', background: Theme.panel }, [
          this.text,
          this.progress,
        ]),
      ]),
    );
  }

  override onUpdate(): void {
    const lamp = Game.paused ? undefined : this.lamps.find((candidate) => candidate.canBeLit);
    this.layer.visible = lamp !== undefined;
    if (!lamp) return;

    const { light } = controlsFor(Input.lastDevice);
    this.text.text = `Hold ${light} to ${lamp.isBurning ? 'fill' : 'light'} the lamp`;
    this.progress.value = lamp.lightingProgress;
  }
}
