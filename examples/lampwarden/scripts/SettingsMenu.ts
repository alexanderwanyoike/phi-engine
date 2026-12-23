import { Settings } from 'phi-engine/settings';
import { type Anchor, Button, Choice, type Layer, Text } from 'phi-engine/ui';
import { busSlider, sliderValue } from './busSlider';
import { menuLayer } from './menuLayer';
import { nearestIndex } from './nearestIndex';

/** The text scale of each option of the text size. */
const TEXT_SCALES = [1, 1.5, 2];

/** The settings of the player. They replace the menu that opens them, until Back. */
export class SettingsMenu {
  readonly layer: Layer;

  private readonly menu: Layer;

  private readonly textSize = new Choice(
    'Text size',
    TEXT_SCALES.map((scale) => `${scale * 100}%`),
    (index) => {
      Settings.textScale = TEXT_SCALES[index];
    },
  );

  private readonly music = busSlider('Music', 'music');

  private readonly effects = busSlider('Effects', 'effects');

  constructor(menu: Layer, anchor: Anchor = 'center') {
    this.menu = menu;
    this.layer = menuLayer(
      [
        new Text('Settings', { size: 'title' }),
        this.textSize,
        this.music,
        this.effects,
        new Button('Back', () => this.close()),
      ],
      { anchor, order: 2, visible: false },
    );
  }

  get isOpen(): boolean {
    return this.layer.visible;
  }

  /** A tool or another menu can change the settings while this menu is closed. */
  open(): void {
    this.textSize.selected = nearestIndex(TEXT_SCALES, Settings.textScale);
    this.music.value = sliderValue('music');
    this.effects.value = sliderValue('effects');
    this.menu.visible = false;
    this.layer.visible = true;
  }

  /** Closes and saves the settings, if they are open. */
  close(): void {
    if (!this.isOpen) return;
    this.layer.visible = false;
    this.menu.visible = true;
    Settings.save();
  }
}
