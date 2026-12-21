import { Component, registerComponents } from 'phi-engine/scene';
import { Button, Choice, Column, Layer, Slider, Text, Theme, Toggle } from 'phi-engine/ui';

/** The night number of a HUD in the display font of the project. */
class NightNumber extends Component {
  override onStart(): void {
    this.ui.add(new Layer({}, [new Text('Night 1', { font: 'fonts/Exo2-Regular.ttf' })]));
  }
}

/** A menu that takes the font of the theme, with one text in the engine font. */
class ThemedMenu extends Component {
  override onStart(): void {
    Theme.font = 'fonts/Exo2-Regular.ttf';
    this.ui.add(
      new Layer({}, [
        new Column({}, [
          new Text('Paused'),
          new Text('v1.2', { font: null }),
          new Button('Resume', () => {}),
          new Choice('Text size', ['100%', '150%'], () => {}),
        ]),
      ]),
    );
  }
}

/** A text with a wrong size or font, or a choice with a font that phi.toml does not list. */
class WrongText extends Component {
  value = '';

  override onStart(): void {
    if (this.value === 'theme') {
      Theme.font = 'Bangers';
      return;
    }
    if (this.value === 'button') {
      this.ui.add(new Layer({}, [new Button('Go', () => {}, { font: 'Bangers' })]));
      return;
    }
    if (this.value === 'toggle') {
      const toggle = new Toggle('Subtitles', () => {});
      this.ui.add(new Layer({}, [toggle]));
      toggle.font = 'Bangers';
      return;
    }
    if (this.value === 'choice') {
      Theme.font = 'fonts/Exo2-Regular.ttf';
      this.ui.add(
        new Layer({}, [new Choice('Size', ['1'], () => {}, { font: 'fonts/Exo2-Regulr.ttf' })]),
      );
      return;
    }
    const text = new Text('Night 1');
    this.ui.add(new Layer({}, [text]));
    if (this.value === 'size') text.size = 12;
    if (this.value === 'font') text.font = 'Bangers';
    if (this.value === 'unlisted') text.font = 'fonts/Exo2-Regulr.ttf';
  }
}

/** A text with the letter height of its prop. */
class SizedText extends Component {
  size = 0;

  override onStart(): void {
    this.ui.add(new Layer({}, [new Text('Night 1', { size: this.size })]));
  }
}

const EXO = 'fonts/Exo2-Regular.ttf';

/** Controls in Exo 2 that go back to the engine font on the fifth update. */
class ControlFonts extends Component {
  private readonly controls = [
    new Button('Resume', () => {}, { font: EXO }),
    new Toggle('Subtitles', () => {}, { font: EXO }),
    new Slider('Volume', () => {}, { font: EXO }),
    new Choice('Text size', ['100%'], () => {}, { font: EXO }),
  ];

  private updates = 0;

  override onStart(): void {
    this.ui.add(new Layer({}, [new Column({}, this.controls)]));
  }

  override onUpdate(): void {
    this.updates += 1;
    if (this.updates !== 5) return;
    for (const control of this.controls) control.font = null;
  }
}

registerComponents({ ControlFonts, NightNumber, SizedText, ThemedMenu, WrongText });
