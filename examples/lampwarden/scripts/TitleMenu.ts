import { Game } from 'phi-engine/game';
import { Input, Press } from 'phi-engine/input';
import { Color } from 'phi-engine/math';
import { Component, Scene } from 'phi-engine/scene';
import { Button, Layer, Text } from 'phi-engine/ui';
import { DISPLAY_FONT } from './displayFont';
import { menuLayer } from './menuLayer';
import { playMusic, THEME } from './music';
import { GAME_SCENE } from './scenePaths';
import { SettingsMenu } from './SettingsMenu';

const LAMP_GOLD = new Color(0.96, 0.8, 0.45);
const SOOT = new Color(0.12, 0.06, 0.03);

/**
 * The glowing title and the menu of the title scene. The menu starts the game, opens the settings,
 * or quits.
 */
export class TitleMenu extends Component {
  private menu!: Layer;

  private settings!: SettingsMenu;

  override onStart(): void {
    playMusic(THEME);
    this.ui.add(
      new Layer({ anchor: 'top', offset: [0, 48], bloom: true }, [
        new Text('Lampwarden', {
          font: DISPLAY_FONT,
          size: 72,
          color: LAMP_GOLD,
          outline: { width: 6, color: SOOT },
          emissive: 1.4,
        }),
      ]),
    );
    const items = [
      new Text('Light the lamps before your oil runs out.'),
      new Button('Start', () => Scene.change(GAME_SCENE)),
      new Button('Settings', () => this.settings.open()),
    ];
    if (Game.canQuit) {
      items.push(new Button('Quit', () => Game.quit()));
    }
    this.menu = this.ui.add(menuLayer(items, { anchor: 'left' }));
    this.settings = new SettingsMenu(this.menu, 'left');
    this.ui.add(this.settings.layer);
  }

  override onUpdate(): void {
    if (this.settings.isOpen && Input.action('ui_back', Press.WasPressed)) {
      this.settings.close();
    }
  }
}
