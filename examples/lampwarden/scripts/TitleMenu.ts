import { Game } from 'phi-engine/game';
import { Input } from 'phi-engine/input';
import { Component, Scene } from 'phi-engine/scene';
import { Button, type Layer, Text } from 'phi-engine/ui';
import { menuLayer } from './menuLayer';
import { GAME_SCENE } from './scenePaths';
import { SettingsMenu } from './SettingsMenu';

/** The menu of the title scene. It starts the game, opens the settings, or quits. */
export class TitleMenu extends Component {
  private menu!: Layer;

  private settings!: SettingsMenu;

  override onStart(): void {
    const items = [
      new Text('Lampwarden', { size: 'title' }),
      new Text('Light the five lamps before your oil runs out.'),
      new Button('Start', () => Scene.change(GAME_SCENE)),
      new Button('Settings', () => this.openSettings()),
    ];
    if (Game.canQuit) {
      items.push(new Button('Quit', () => Game.quit()));
    }
    this.menu = this.ui.add(menuLayer(items, { anchor: 'left' }));
    this.settings = new SettingsMenu(() => this.closeSettings(), 'left');
    this.ui.add(this.settings.layer);
  }

  override onUpdate(): void {
    if (this.settings.isOpen && Input.actionJustPressed('ui_back')) {
      this.closeSettings();
    }
  }

  private openSettings(): void {
    this.menu.visible = false;
    this.settings.open();
  }

  private closeSettings(): void {
    this.settings.close();
    this.menu.visible = true;
  }
}
