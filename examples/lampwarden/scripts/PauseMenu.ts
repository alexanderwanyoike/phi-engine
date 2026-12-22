import { Game } from 'phi-engine/game';
import { Input, Press } from 'phi-engine/input';
import { Component, Scene } from 'phi-engine/scene';
import { Button, type Layer, Text } from 'phi-engine/ui';
import { findComponent } from './findComponent';
import { menuLayer } from './menuLayer';
import { fadeMusic } from './music';
import { Night } from './Night';
import { TITLE_SCENE } from './scenePaths';
import { SettingsMenu } from './SettingsMenu';

/** The volume of the music track while the menu is open, and while it is closed. */
const PAUSED_MUSIC = 0.3;
const FULL_MUSIC = 1;
const MUSIC_FADE_SECONDS = 0.4;

/**
 * The menu of a game that the player paused. Escape or the Start button goes back, and then
 * resumes.
 */
export class PauseMenu extends Component {
  static override runsWhenPaused = true;

  private night!: Night;

  private menu!: Layer;

  private settings!: SettingsMenu;

  override onStart(): void {
    this.night = findComponent(this.scene, Night);
    this.menu = this.ui.add(
      menuLayer(
        [
          new Text('Paused', { size: 'title' }),
          new Button('Resume', () => Game.resume()),
          new Button('Settings', () => this.settings.open()),
          new Button('Restart', () => this.restart()),
          new Button('Title', () => Scene.change(TITLE_SCENE)),
        ],
        { visible: false },
      ),
    );
    this.settings = new SettingsMenu(this.menu);
    this.ui.add(this.settings.layer);
  }

  override onUpdate(): void {
    // The window host ends a pause for the focus by itself, so a menu would close with no
    // choice of the player.
    if (Game.pauseReason !== 'game') {
      if (this.isOpen) this.hide();
      return;
    }
    // The press that paused the game must not also close the menu, so a press goes back
    // only while the menu is already on the screen.
    if (!this.isOpen) {
      this.show();
    } else if (
      Input.action('ui_back', Press.WasPressed) ||
      Input.action('pause', Press.WasPressed)
    ) {
      this.back();
    }
  }

  // A scene change ends the pause with no last update, so the music must come back here.
  override onDestroy(): void {
    if (this.isOpen) fadeMusic(FULL_MUSIC, MUSIC_FADE_SECONDS);
  }

  private get isOpen(): boolean {
    return this.menu.visible || this.settings.isOpen;
  }

  private show(): void {
    this.menu.visible = true;
    fadeMusic(PAUSED_MUSIC, MUSIC_FADE_SECONDS);
  }

  private hide(): void {
    this.settings.close();
    this.menu.visible = false;
    fadeMusic(FULL_MUSIC, MUSIC_FADE_SECONDS);
  }

  private back(): void {
    if (this.settings.isOpen) {
      this.settings.close();
    } else {
      Game.resume();
    }
  }

  private restart(): void {
    this.night.start(this.night.number);
    Game.resume();
  }
}
