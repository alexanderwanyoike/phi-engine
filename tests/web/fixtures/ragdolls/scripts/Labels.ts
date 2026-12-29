import { Component } from 'phi-engine/scene';
import { Layer, Text } from 'phi-engine/ui';

/** The name of each part of the scene, with its move from the top centre of the screen. */
const LABELS: readonly (readonly [string, number, number])[] = [
  ['Limp fall', -316, 0],
  ['Powered hit', -193, 28],
  ['From the spine', -69, 0],
  ['Blend back', 53, 28],
  ['3D panel', 200, 0],
  ['2D panel', 316, 28],
];

/** Shows the name of each part of the scene above it. */
export class Labels extends Component {
  override onStart(): void {
    for (const [text, x, y] of LABELS) {
      this.ui.add(new Layer({ anchor: 'top', offset: [x, y] }, [new Text(text)]));
    }
  }
}
