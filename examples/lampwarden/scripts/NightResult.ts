import { Component, Scene } from 'phi-engine/scene';
import { Button, type Layer, Text } from 'phi-engine/ui';
import { findComponent } from './findComponent';
import { Lamp } from './Lamp';
import { menuLayer } from './menuLayer';
import { Night, type NightPhase } from './Night';
import { TITLE_SCENE } from './scenePaths';

/** The texts and the next night of the screen at the end of a night. */
interface ResultScreen {
  heading: string;
  detail: (night: Night, lamps: number) => string;
  /** The label of the button that starts the next night. */
  next: string;
  nextNight: (night: Night) => number;
}

const SCREENS: Record<Exclude<NightPhase, 'play'>, ResultScreen> = {
  dawn: {
    heading: 'Dawn',
    detail: ({ number }, lamps) =>
      `All ${lamps} lamps burned until dawn. Night ${number + 1} is harder.`,
    next: 'Next night',
    nextNight: ({ number }) => number + 1,
  },
  lost: {
    heading: 'The lantern went out',
    detail: ({ number }) => `You can play night ${number} again.`,
    next: 'Play again',
    nextNight: ({ number }) => number,
  },
  won: {
    heading: 'You kept the light',
    detail: ({ nights }) => `The lamps burned through all ${nights} nights.`,
    next: 'Play again',
    nextNight: () => 1,
  },
};

/** Shows the result at the end of a night, and lets the player choose what comes next. */
export class NightResult extends Component {
  private night!: Night;

  private lamps = 0;

  private layer!: Layer;

  private heading!: Text;

  private detail!: Text;

  private next!: Button;

  override onStart(): void {
    this.night = findComponent(this.scene, Night);
    this.lamps = this.scene.findAllWith(Lamp).length;
    this.heading = new Text('', { size: 'heading' });
    this.detail = new Text('');
    this.next = new Button('', () => this.startNext());
    this.layer = this.ui.add(
      menuLayer(
        [
          this.heading,
          this.detail,
          this.next,
          new Button('Title', () => Scene.change(TITLE_SCENE)),
        ],
        { visible: false },
      ),
    );
  }

  override onUpdate(): void {
    const { phase } = this.night;
    this.layer.visible = phase !== 'play';
    if (phase === 'play') return;

    const screen = SCREENS[phase];
    this.heading.text = screen.heading;
    this.detail.text = screen.detail(this.night, this.lamps);
    this.next.label = screen.next;
  }

  private startNext(): void {
    const { phase } = this.night;
    if (phase !== 'play') this.night.start(SCREENS[phase].nextNight(this.night));
  }
}
