import { Vector3 } from 'phi-engine/math';
import { Component, type Entity } from 'phi-engine/scene';

/** Moves with another entity. The offset turns with its owner. */
export class AttachedPart extends Component {
  public ownerName = '';

  public offsetX = 0;

  public offsetY = 0;

  public offsetZ = 0;

  private owner!: Entity;

  override onStart(): void {
    const owner = this.scene.findByName(this.ownerName);
    if (!owner) {
      throw new Error(`${this.entity.name} needs an entity named "${this.ownerName}"`);
    }
    this.owner = owner;
  }

  override onFixedUpdate(_dt: number): void {
    const { position, rotation } = this.owner.transform3d;
    const offset = rotation.rotate(new Vector3(this.offsetX, this.offsetY, this.offsetZ));
    this.transform3d.position = position.add(offset);
    this.transform3d.rotation = rotation;
  }
}
