import { Component, registerComponents } from 'phi-engine/scene';
import { Button, Choice, Column, Layer, Text, Theme } from 'phi-engine/ui';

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

registerComponents({ NightNumber, ThemedMenu });
