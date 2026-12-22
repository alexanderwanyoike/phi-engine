import { Color } from 'phi-engine/math';
import { Component, registerComponents } from 'phi-engine/scene';
import { Layer, Text, type TextOutline } from 'phi-engine/ui';

const INK = new Color(0.05, 0.06, 0.1);
const ALARM = new Color(0.86, 0.18, 0.1);

/** A clock with an ink outline that turns to a wider alarm outline, then to no outline. */
class RunClock extends Component {
  private readonly clock = new Text('02:41', { size: 64, outline: { width: 4, color: INK } });

  private updates = 0;

  override onStart(): void {
    this.ui.add(new Layer({}, [this.clock]));
  }

  override onUpdate(): void {
    this.updates += 1;
    if (this.updates === 3) {
      const color = ALARM.clone();
      this.clock.outline = { width: 6, color };
      // The text keeps its own copy, so a change to the given colour does not change it.
      color.r = 0;
      const outline = this.clock.outline;
      if (!Object.isFrozen(outline) || !Object.isFrozen(outline.color)) {
        throw new Error('Text.outline gives a frozen copy');
      }
      if (outline === this.clock.outline || outline.color.r !== ALARM.r) {
        throw new Error('Text.outline gives a new copy of the set outline');
      }
    }
    if (this.updates === 6) this.clock.outline = null;
  }
}

/** A text with an outline width that is out of range, as an option or as a property. */
class WrongOutline extends Component {
  value = '';

  width = 0;

  override onStart(): void {
    if (this.value === 'option') {
      this.ui.add(new Layer({}, [new Text('Night 1', { outline: { width: this.width, color: INK } })]));
      return;
    }
    const text = new Text('Night 1');
    this.ui.add(new Layer({}, [text]));
    text.outline = { width: this.width, color: INK };
  }
}

/** An outline with a text width or a null colour, as an option or as a property. */
class OddOutline extends Component {
  value = '';

  odd = '';

  override onStart(): void {
    // A script without type checks can give these values.
    const outline = (
      this.odd === 'width' ? { width: '4', color: INK } : { width: 4, color: null }
    ) as unknown as TextOutline;
    if (this.value === 'option') {
      this.ui.add(new Layer({}, [new Text('Night 1', { outline })]));
      return;
    }
    const text = new Text('Night 1');
    this.ui.add(new Layer({}, [text]));
    text.outline = outline;
  }
}

registerComponents({ RunClock, WrongOutline, OddOutline });
