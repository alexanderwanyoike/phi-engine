import { Input } from 'phi-engine/input';
import { Settings } from 'phi-engine/settings';
import {
  type Anchor,
  Button,
  Choice,
  type ComponentUi,
  type Element,
  type Layer,
  Text,
} from 'phi-engine/ui';
import { busSlider, sliderValue } from './busSlider';
import { DisplayMenu } from './DisplayMenu';
import { menuLayer } from './menuLayer';
import { nearestIndex } from './nearestIndex';
import { SaveNotice } from './SaveNotice';
import { vibrationSlider, vibrationValue } from './vibrationSlider';

/** The text scale of each option of the text size. */
const TEXT_SCALES = [1, 1.5, 2];

/** The settings of the player. They replace the menu that opens them, until Back. */
export class SettingsMenu {
  private readonly menu: Layer;

  private readonly layer: Layer;

  private readonly display: DisplayMenu;

  private readonly notice: SaveNotice;

  private readonly textSize = new Choice(
    'Text size',
    TEXT_SCALES.map((scale) => `${scale * 100}%`),
    (index) => {
      Settings.textScale = TEXT_SCALES[index];
    },
  );

  private readonly music = busSlider('Music', 'music');

  private readonly effects = busSlider('Effects', 'effects');

  private readonly vibration = vibrationSlider();

  constructor(ui: ComponentUi, menu: Layer, anchor: Anchor = 'center') {
    this.menu = menu;
    this.notice = new SaveNotice(menu);
    const items: Element[] = [
      new Text('Settings', { size: 'title' }),
      this.textSize,
      this.music,
      this.effects,
    ];
    // A player can connect a gamepad later, so only a system with no vibration hides the slider.
    if (Input.vibration !== 'unsupported') items.push(this.vibration);
    if (DisplayMenu.isSupported) {
      items.push(new Button('Display', () => this.display.open()));
    }
    items.push(new Button('Back', () => this.close()));
    this.layer = ui.add(menuLayer(items, { anchor, order: 2, visible: false }));
    this.display = new DisplayMenu(ui, this.layer, anchor);
  }

  get isOpen(): boolean {
    return this.layer.visible || this.display.isOpen;
  }

  /** A tool or another menu can change the settings while this menu is closed. */
  open(): void {
    this.textSize.selected = nearestIndex(TEXT_SCALES, Settings.textScale);
    this.music.value = sliderValue('music');
    this.effects.value = sliderValue('effects');
    this.vibration.value = vibrationValue();
    this.menu.visible = false;
    this.layer.visible = true;
  }

  /** Closes and saves the settings, if they are open. */
  close(): void {
    if (!this.isOpen) return;
    this.display.close();
    this.layer.visible = false;
    this.menu.visible = true;
    Settings.save();
  }

  /** Goes one step back, from the prompt or from the page that is open. */
  back(): void {
    if (this.display.isOpen) {
      this.display.back();
    } else {
      this.close();
    }
  }

  update(): void {
    this.display.update();
    this.notice.update();
  }
}
