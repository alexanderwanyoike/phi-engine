import { Component } from 'phi-engine/scene';
import { Settings } from 'phi-engine/settings';
import { Layer, Text } from 'phi-engine/ui';
import { destroyCounts } from './lifecycle';

/**
 * Shows a text. Puts the number of counted components that got onDestroy() exactly once in x,
 * the number of counted components that started in y, and the text scale in z.
 */
export class Report extends Component {
  override onStart(): void {
    this.ui.add(new Layer({}, [new Text('Second scene')]));
    this.report();
  }

  override onUpdate(_dt: number): void {
    this.report();
  }

  private report(): void {
    this.transform2d.x = [...destroyCounts.values()].filter((count) => count === 1).length;
    this.transform2d.y = destroyCounts.size;
    this.transform2d.z = Settings.textScale;
  }
}
