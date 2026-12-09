import { Vector3 } from 'phi-engine/math';
import { CharacterBody3D } from 'phi-engine/physics';
import { Component, registerComponents, type Entity } from 'phi-engine/scene';

function requireBody(entity: Entity): CharacterBody3D {
  const body = entity.get(CharacterBody3D);
  if (!body) throw new Error('Expected a character.');
  return body;
}

function record(witness: Entity | null, player: Entity, body: CharacterBody3D): void {
  if (!witness) throw new Error('Expected the witness.');
  witness.transform3d.position = new Vector3(
    player.transform3d.x, player.transform3d.y, body.isOnFloor() ? 1 : 0,
  );
}

class StepProbe extends Component {
  override onFixedUpdate(): void {
    const body = requireBody(this.entity);
    this.transform3d.position = new Vector3(0, 0.51, -4);
    body.velocity = new Vector3(45, 0, 0);
    body.moveAndSlide();
    for (let i = 0; i < 3; i += 1) {
      body.velocity = new Vector3(12, -6, 0);
      body.moveAndSlide();
    }
    record(this.scene.findByName('Low result'), this.entity, body);

    this.transform3d.position = new Vector3(0, 0.51, 0);
    body.velocity = new Vector3(45, 0, 0);
    body.moveAndSlide();
    record(this.scene.findByName('High result'), this.entity, body);

    body.maxStepHeight = 0.2;
    this.transform3d.position = new Vector3(0, 0.51, -4);
    body.velocity = new Vector3(45, 0, 0);
    body.moveAndSlide();
    record(this.scene.findByName('Limited result'), this.entity, body);

    body.maxStepHeight = 0.3;
    body.minStepWidth = 1.5;
    this.transform3d.position = new Vector3(0, 0.51, -4);
    body.velocity = new Vector3(45, 0, 0);
    body.moveAndSlide();
    record(this.scene.findByName('Width result'), this.entity, body);

    body.maxStepHeight = 0;
    body.minStepWidth = 0.1;
    this.transform3d.position = new Vector3(0, 0.51, -4);
    body.velocity = new Vector3(45, 0, 0);
    body.moveAndSlide();
    record(this.scene.findByName('Zero step result'), this.entity, body);
  }
}

class SlopeProbe extends Component {
  override onFixedUpdate(): void {
    const body = requireBody(this.entity);
    for (const [z, name] of [[20, 'Shallow result'], [24, 'Steep result']] as const) {
      this.transform3d.position = new Vector3(0, 2, z);
      body.velocity = new Vector3(0, -120, 0);
      body.moveAndSlide();
      for (let i = 0; i < 5; i += 1) {
        body.velocity = new Vector3(0, -1, 0);
        body.moveAndSlide();
      }
      record(this.scene.findByName(name), this.entity, body);
    }

    body.floorMaxAngle = Math.PI / 12;
    this.transform3d.position = new Vector3(0, 2, 20);
    body.velocity = new Vector3(0, -120, 0);
    body.moveAndSlide();
    for (let i = 0; i < 5; i += 1) {
      body.velocity = new Vector3(0, -1, 0);
      body.moveAndSlide();
    }
    record(this.scene.findByName('Strict slope result'), this.entity, body);
  }
}

class SnapProbe extends Component {
  override onFixedUpdate(): void {
    const body = requireBody(this.entity);
    this.transform3d.position = new Vector3(-0.5, 0.56, 8);
    body.velocity = new Vector3(78, 0, 0);
    body.moveAndSlide();
    record(this.scene.findByName('Snap result'), this.entity, body);

    this.transform3d.position = new Vector3(-0.5, 0.58, 8);
    body.velocity = new Vector3(78, -0.5, 0);
    body.moveAndSlide();
    const velocity = this.scene.findByName('Snap velocity');
    if (!velocity) throw new Error('Expected the snap velocity witness.');
    velocity.transform3d.position = new Vector3(body.velocity.y, this.transform3d.y, body.isOnFloor() ? 1 : 0);

    this.transform3d.position = new Vector3(-0.5, 0.56, 8);
    body.velocity = new Vector3(78, 12, 0);
    body.moveAndSlide();
    record(this.scene.findByName('Jump result'), this.entity, body);

    this.transform3d.position = new Vector3(-0.5, 0.56, 6);
    body.velocity = new Vector3(78, 12, 0);
    body.moveAndSlide();
    record(this.scene.findByName('Blocked jump result'), this.entity, body);

    body.floorSnapLength = 0;
    this.transform3d.position = new Vector3(-0.5, 0.56, 8);
    body.velocity = new Vector3(78, 0, 0);
    body.moveAndSlide();
    record(this.scene.findByName('No snap result'), this.entity, body);

    this.transform3d.position = new Vector3(4, 0.55, 8);
    body.velocity = new Vector3(0, -0.5, 0);
    body.moveAndSlide();
    const noSnapVelocity = this.scene.findByName('No snap velocity');
    if (!noSnapVelocity) throw new Error('Expected the disabled snap velocity witness.');
    noSnapVelocity.transform3d.position = new Vector3(body.velocity.y, this.transform3d.y, body.isOnFloor() ? 1 : 0);
  }
}

class ContactProbe extends Component {
  override onFixedUpdate(): void {
    const body = requireBody(this.entity);
    this.transform3d.position = new Vector3(0, 0.558, 28);
    body.velocity = new Vector3();
    body.moveAndSlide();
    const witness = this.scene.findByName('Seam normal');
    if (!witness) throw new Error('Expected the seam normal witness.');
    witness.transform3d.position = body.getFloorNormal();
  }
}

registerComponents({ StepProbe, SlopeProbe, SnapProbe, ContactProbe });
