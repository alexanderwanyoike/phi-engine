import { Audio, type AudioBusName } from 'phi-engine/audio';
import { Game } from 'phi-engine/game';
import { Input, Press } from 'phi-engine/input';
import { Component } from 'phi-engine/scene';
import { Settings } from 'phi-engine/settings';
import { Button, Column, Layer, Slider, Text, Theme } from 'phi-engine/ui';
import { Soundtrack } from './Soundtrack';

/** The volume of the music track while the menu is open. */
const PAUSED_MUSIC = 0.3;
/** The volume of the music track while the menu is closed. */
const FULL_MUSIC = 1;
const MUSIC_FADE_SECONDS = 0.4;

/** The volume of the bus on a slider from 0 to 100. */
function sliderValue(name: AudioBusName): number {
  return Math.round(Math.min(Audio.bus(name).volume, 1) * 100);
}

/** A slider from 0 to 100 for the volume of a bus. */
function busSlider(label: string, name: AudioBusName): Slider {
  const bus = Audio.bus(name);
  return new Slider(
    label,
    (value) => {
      bus.volume = value / 100;
    },
    { min: 0, max: 100, step: 10, value: sliderValue(name) },
  );
}

/**
 * The menu of a game that the player paused, with a slider for each bus. Escape resumes, and a
 * close saves the settings.
 */
export class PauseMenu extends Component {
  static override runsWhenPaused = true;

  private soundtrack!: Soundtrack;

  private menu!: Layer;

  private music!: Slider;

  private effects!: Slider;

  override onStart(): void {
    const soundtrack = this.getComponent(Soundtrack);
    if (!soundtrack) {
      throw new Error('PauseMenu needs a Soundtrack on its entity');
    }
    this.soundtrack = soundtrack;
    this.music = busSlider('Music', 'music');
    this.effects = busSlider('Effects', 'effects');
    this.menu = this.ui.add(
      new Layer({ anchor: 'center', modal: true, order: 1, visible: false }, [
        new Column({ padding: 32, gap: 16, align: 'stretch', background: Theme.panel }, [
          new Text('Paused', { size: 'title' }),
          this.music,
          this.effects,
          new Button('Resume', () => Game.resume()),
        ]),
      ]),
    );
  }

  override onUpdate(): void {
    // The window host ends a pause for the focus by itself, so the menu shows only in a pause
    // of the game.
    if (Game.pauseReason !== 'game') {
      if (this.menu.visible) this.hide();
      return;
    }
    // The press that paused the game must not also close the menu.
    if (!this.menu.visible) {
      this.show();
    } else if (
      Input.action('ui_back', Press.WasPressed) ||
      Input.action('pause', Press.WasPressed)
    ) {
      Game.resume();
    }
  }

  /** A tool can change a bus while the menu is closed. */
  private show(): void {
    this.music.value = sliderValue('music');
    this.effects.value = sliderValue('effects');
    this.menu.visible = true;
    this.soundtrack.fadeTo(PAUSED_MUSIC, MUSIC_FADE_SECONDS);
  }

  /** One save writes all settings, so the sliders do not save each change. */
  private hide(): void {
    this.menu.visible = false;
    this.soundtrack.fadeTo(FULL_MUSIC, MUSIC_FADE_SECONDS);
    Settings.save();
  }
}
