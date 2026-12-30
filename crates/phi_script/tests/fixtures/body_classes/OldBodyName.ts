import { Body, Body3D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

export class OldBodyName extends Component {
  override onStart(): void {
    const crate = this.scene.spawn({ body: { kind: 'dynamic' }, transform3d: {} });
    const sprite = this.scene.spawn({ body: { kind: 'dynamic' }, transform2d: {} });
    if (Body !== Body3D) throw new Error('Body must be a second name of Body3D.');
    if (crate.get(Body)?.kind !== 'dynamic') throw new Error('get(Body) must work in 3D.');
    if (sprite.get(Body) !== null) throw new Error('get(Body) must give null in 2D.');
    this.transform2d.x = 1;
  }
}
