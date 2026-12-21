import { Component, registerComponents } from 'phi-engine/scene';
import { Layer, Text } from 'phi-engine/ui';

/** A title that glows in a bloom layer, then stops glowing and gets darker. */
class GlowingTitle extends Component {
  private readonly title = new Text('GAME OVER', { size: 'title', emissive: 4 });

  private readonly layer = new Layer({ bloom: true }, [this.title]);

  private updates = 0;

  override onStart(): void {
    this.ui.add(this.layer);
  }

  override onUpdate(): void {
    this.updates += 1;
    if (this.updates !== 5) return;
    this.layer.bloom = false;
    this.title.emissive = 0.5;
  }
}

/** A text with an emissive value that Rust cannot take. */
class WrongEmissive extends Component {
  value = '';

  override onStart(): void {
    if (this.value === 'option') {
      this.ui.add(new Layer({}, [new Text('Night 1', { emissive: -1 })]));
      return;
    }
    const text = new Text('Night 1');
    this.ui.add(new Layer({}, [text]));
    text.emissive = Number.POSITIVE_INFINITY;
  }
}

registerComponents({ GlowingTitle, WrongEmissive });
