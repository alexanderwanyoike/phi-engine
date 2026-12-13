import { Component, registerComponents } from 'phi-engine/scene';

/** Bobs and turns its entity, as a pickup or a patrol enemy does in each fixed step. */
class Mover extends Component {
  public phase = 0;

  private time = 0;

  override onFixedUpdate(dt: number): void {
    this.time += dt;
    this.transform3d.y = 1 + Math.sin(this.time * 2 + this.phase);
    this.transform3d.rotateY(dt);
  }
}

registerComponents({ Mover });
