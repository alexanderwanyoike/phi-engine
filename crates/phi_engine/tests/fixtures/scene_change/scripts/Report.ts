import { Component } from 'phi-engine/scene';
import { Layer, Text } from 'phi-engine/ui';
import { destroyCounts } from './lifecycle';

/**
 * Shows a text. Puts the number of counted components that got onDestroy() exactly once in x,
 * and the number of counted components that started in y.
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
  }
}
