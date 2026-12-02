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
    const { x, y, z, rotY } = this.owner.transform3d;
    const cos = Math.cos(rotY);
    const sin = Math.sin(rotY);
    this.transform3d.x = x + this.offsetX * cos + this.offsetZ * sin;
    this.transform3d.y = y + this.offsetY;
    this.transform3d.z = z - this.offsetX * sin + this.offsetZ * cos;
    this.transform3d.rotY = rotY;
  }
}
