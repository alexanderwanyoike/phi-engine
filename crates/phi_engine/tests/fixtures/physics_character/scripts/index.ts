import { Vector3 } from 'phi-engine/math';
import { CharacterBody3D } from 'phi-engine/physics';
import { Component, registerComponents } from 'phi-engine/scene';
import { ParentCharacterProbe } from './ParentCharacterProbe';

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

class IdleCharacterProbe extends Component {
  override onFixedUpdate(): void {
    const body = this.get(CharacterBody3D);
    if (!body) throw new Error('Expected a character.');
    body.velocity = new Vector3(0, -120, 0);
    body.moveAndSlide();
    body.velocity = new Vector3();
    body.moveAndSlide();
    if (!body.isOnFloor() || body.getFloorNormal().y < 0.99) {
      throw new Error('A stationary character must stay on the floor.');
    }
    const witness = this.scene.findByName('Results');
    if (witness) witness.transform3d.x = this.transform3d.y;
  }
}

class NewCharacterProbe extends Component {
  override onFixedUpdate(): void {
    const existing = this.scene.findByName('New character');
    if (existing) {
      const body = existing.get(CharacterBody3D);
      if (!body) throw new Error('Expected a new character.');
      body.velocity = new Vector3(0, -120, 0);
      body.moveAndSlide();
      return;
    }
    const spawned = this.scene.spawn({
      name: 'New character',
      transform3d: { x: -4, y: 2 },
      characterBody: {},
      collider3d: {},
    });
    try {
      spawned.get(CharacterBody3D)?.moveAndSlide();
    } catch (error) {
      if (error instanceof Error && error.message.includes('next sync')) return;
      throw error;
    }
    throw new Error('A same-phase character spawn must wait for physics sync.');
  }
}

class CharacterSettingsProbe extends Component {
  override onStart(): void {
    const body = this.get(CharacterBody3D);
    if (!body) throw new Error('Expected a character.');
    const margin = body.safeMargin;
    const angle = body.floorMaxAngle;
    let rejected = 0;
    for (const check of [() => { body.safeMargin = 0; }, () => { body.floorMaxAngle = Math.PI; }]) {
      try { check(); } catch (error) {
        if (error instanceof RangeError) rejected += 1;
      }
    }
    if (rejected !== 2 || body.safeMargin !== margin || body.floorMaxAngle !== angle) {
      throw new Error('Invalid character settings must fail before they are stored.');
    }
  }
}

class CornerProbe extends Component {
  override onFixedUpdate(): void {
    const body = this.get(CharacterBody3D);
    if (!body) throw new Error('Expected a character.');
    this.transform3d.position = new Vector3(1.995, 0.53, 0);
    body.velocity = new Vector3();
    body.moveAndSlide();
    if (!body.isOnFloor() || body.getFloorNormal().y < 0.99) {
      throw new Error('A character standing at the wall must still find the floor.');
    }
    const witness = this.scene.findByName('Results');
    if (witness) witness.transform3d.x = 1;
  }
}

registerComponents({ CharacterProbe, WrongPhaseProbe, IdleCharacterProbe, NewCharacterProbe, CharacterSettingsProbe, CornerProbe, ParentCharacterProbe });
