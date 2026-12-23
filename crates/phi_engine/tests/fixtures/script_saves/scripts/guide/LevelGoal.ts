import { Component, type Entity } from 'phi-engine/scene';
import { LevelsFile } from './levelsFile';

/** The goal of a level, which is a sensor. It opens the next level. */
export class LevelGoal extends Component {
  public level = 1;

  override onTriggerEnter(other: Entity): void {
    if (other.name !== 'Player') return;
    const { highestLevel } = LevelsFile.load();
    if (this.level >= highestLevel) LevelsFile.save({ highestLevel: this.level + 1 });
  }
}
