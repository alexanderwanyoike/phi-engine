import { Vector2 } from 'phi-engine/math';
import { Component, type Entity } from 'phi-engine/scene';

/** Counts the trigger events of its entity in the position of the witness entity. */
export class TriggerLog extends Component {
  public witness = '';

  private count(enters: number, exits: number): void {
    const witness = this.scene.findByName(this.witness);
    if (!witness) throw new Error(`Expected the witness ${this.witness}.`);
    witness.transform2d.position = new Vector2(
      witness.transform2d.x + enters,
      witness.transform2d.y + exits,
    );
  }

  override onTriggerEnter(_other: Entity): void {
    this.count(1, 0);
  }

  override onTriggerExit(_other: Entity): void {
    this.count(0, 1);
  }
}
