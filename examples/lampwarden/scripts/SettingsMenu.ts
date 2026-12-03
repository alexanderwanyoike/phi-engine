import { type Anchor, Button, Choice, type Layer, Settings, Text } from 'phi-engine/ui';
import { menuLayer } from './menuLayer';

/** The text scale of each option of the text size. */
const TEXT_SCALES = [1, 1.5, 2];

/** The settings of the player. They replace the menu that opens them, until Back. */
export class SettingsMenu {
  readonly layer: Layer;

  private readonly menu: Layer;

  constructor(menu: Layer, anchor: Anchor = 'center') {
    this.menu = menu;
    const selected = Math.max(0, TEXT_SCALES.indexOf(Settings.textScale));
    this.layer = menuLayer(
      [
        new Text('Settings', { size: 'title' }),
        new Choice(
          'Text size',
          TEXT_SCALES.map((scale) => `${scale * 100}%`),
          (index) => {
            Settings.textScale = TEXT_SCALES[index];
          },
          { selected },
        ),
        new Button('Back', () => this.close()),
      ],
      { anchor, order: 2, visible: false },
    );
  }

  get isOpen(): boolean {
    return this.layer.visible;
  }

  open(): void {
    this.menu.visible = false;
    this.layer.visible = true;
  }

  close(): void {
    this.layer.visible = false;
    this.menu.visible = true;
  }
}
