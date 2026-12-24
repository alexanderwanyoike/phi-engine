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

    // From some starts, the shape cast gives a second, inclined normal for a straight wall, and a
    // part of the velocity into the wall stays. That fault is in the Bug card "A 3D box character
    // that stands still falls through a flat floor".
    this.entity.transform3d.position = new Vector3(0, 0.51, 1);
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

class CharacterPhaseProbe extends Component {
  private rejectMove(): void {
    const body = this.get(CharacterBody3D);
    if (!body) throw new Error('Expected a character.');
    try {
      body.moveAndSlide();
    } catch (error) {
      if (error instanceof Error &&
          error.message.includes('CharacterBody3D.moveAndSlide') &&
          error.message.includes('onFixedUpdate')) return;
      throw error;
    }
    throw new Error('Movement outside the fixed update hook must fail.');
  }

  override onStart(): void {
    this.rejectMove();
    const witness = this.scene.findByName('Results');
    if (witness) witness.transform3d.x = 1;
  }

  override onUpdate(): void {
    this.rejectMove();
    const witness = this.scene.findByName('Results');
    if (witness) witness.transform3d.y = 1;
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
    const checks: [() => void, string, string][] = [
      [() => { body.safeMargin = 0; }, 'CharacterBody3D.safeMargin', 'It got 0'],
      [() => { body.floorMaxAngle = Math.PI; }, 'CharacterBody3D.floorMaxAngle', `It got ${Math.PI}`],
    ];
    for (const [check, field, value] of checks) {
      try { check(); } catch (error) {
        if (error instanceof RangeError && error.message.includes(field) &&
            error.message.includes(value) && error.message.includes('such as')) rejected += 1;
      }
    }
    if (rejected !== 2 || body.safeMargin !== margin || body.floorMaxAngle !== angle) {
      throw new Error('Invalid character settings must fail before they are stored.');
    }
    body.floorMaxAngle = 0;
    if (body.floorMaxAngle !== 0) throw new Error('Zero radians must be valid.');
    body.floorMaxAngle = Math.PI / 2;
    if (body.floorMaxAngle !== Math.PI / 2) throw new Error('A right angle must be valid.');
    body.floorMaxAngle = angle;
    const witness = this.scene.findByName('Results');
    if (witness) witness.transform3d.x = rejected;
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

registerComponents({ CharacterProbe, WrongPhaseProbe, CharacterPhaseProbe, IdleCharacterProbe, NewCharacterProbe, CharacterSettingsProbe, CornerProbe, ParentCharacterProbe });
