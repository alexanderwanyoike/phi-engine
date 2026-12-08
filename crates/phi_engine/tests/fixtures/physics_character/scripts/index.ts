import { Vector3 } from 'phi-engine/math';
import { CharacterBody3D } from 'phi-engine/physics';
import { Component, registerComponents } from 'phi-engine/scene';

class CharacterProbe extends Component {
  private ran = false;

  override onFixedUpdate(): void {
    if (this.ran) return;
    this.ran = true;
    const body = this.entity.get(CharacterBody3D);
    if (!body) throw new Error('Expected a character.');
    const witness = this.scene.findByName('Results');
    if (!witness) throw new Error('Expected Results.');

    body.velocity = new Vector3(0, -120, 0);
    body.moveAndSlide();
    if (!body.isOnFloor() || body.isOnWall() || body.isOnCeiling() || Math.abs(body.velocity.y) > 0.01) {
      throw new Error('Landing must stop the vertical velocity immediately.');
    }
    if (body.getFloorNormal().y < 0.99 || body.getSlideCollisionCount() === 0 ||
        body.getSlideCollision(0)?.entity.name !== 'Floor') {
      throw new Error('Expected the floor collision and its normal.');
    }
    witness.transform3d.x = this.entity.transform3d.y;

    body.velocity = new Vector3(180, 0, 30);
    body.moveAndSlide();
    if (!body.isOnWall() || Math.abs(body.velocity.x) > 0.01 || Math.abs(body.velocity.z - 30) > 0.01 ||
        body.getWallNormal().x > -0.99) {
      throw new Error('A wall must remove only the inward velocity.');
    }
    witness.transform3d.y = this.entity.transform3d.x;

    this.entity.transform3d.position = new Vector3(-2, 1, 0);
    body.velocity = new Vector3(0, 120, 0);
    body.moveAndSlide();
    if (!body.isOnCeiling() || body.isOnWall() || Math.abs(body.velocity.y) > 0.01) {
      throw new Error('The ceiling must stop the jump after a teleport.');
    }
    witness.transform3d.z = this.entity.transform3d.y;
  }
}

class WrongPhaseProbe extends Component {
  override onUpdate(): void {
    const body = this.entity.get(CharacterBody3D);
    if (!body) throw new Error('Expected a character.');
    body.moveAndSlide();
  }
}

registerComponents({ CharacterProbe, WrongPhaseProbe });
