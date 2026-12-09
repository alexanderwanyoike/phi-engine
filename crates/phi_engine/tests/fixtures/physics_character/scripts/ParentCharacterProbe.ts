import { Vector3 } from 'phi-engine/math';
import { CharacterBody3D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

export class ParentCharacterProbe extends Component {
  private step = 0;

  override onFixedUpdate(): void {
    const parent = this.scene.findByName('Parent');
    const witness = this.scene.findByName('Results');
    const body = this.get(CharacterBody3D);
    if (!parent || !witness || !body) throw new Error('Expected the parent, witness and character.');
    this.step += 1;
    if (this.step === 1) {
      parent.transform3d.x = 10;
      body.velocity = new Vector3(0, -120, 0);
      body.moveAndSlide();
      if (!body.isOnFloor()) throw new Error('Expected the floor in world space.');
    } else if (this.step === 2) {
      witness.transform3d.x = this.transform3d.x;
      body.velocity = new Vector3();
      body.moveAndSlide();
    }
  }
}
