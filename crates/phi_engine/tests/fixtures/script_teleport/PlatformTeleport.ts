import { CharacterBody2D, CharacterBody3D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';
import { find, moveBy, reset } from './dimension';

/** Teleports the platform with the hero below it. The hero calls `moveAndSlide()` in each step. */
export class PlatformTeleport extends Component {
  heroFirst = false;

  private steps = 0;

  override onFixedUpdate(): void {
    this.steps += 1;
    const hero = find(this.scene, 'Hero');
    const body = hero.get(CharacterBody2D) ?? hero.get(CharacterBody3D);
    if (!body) throw new Error('The hero has a character body.');
    body.moveAndSlide();
    if (!body.isOnFloor()) throw new Error(`The hero is not on the floor in step ${this.steps}.`);
    if (body.velocity.length() > 0.001) {
      throw new Error(`The hero has the velocity ${String(body.velocity)} in step ${this.steps}.`);
    }
    if (this.steps !== 5) return;
    const platform = find(this.scene, 'Parent');
    moveBy(platform, 40, 7);
    for (const entity of this.heroFirst ? [hero, platform] : [platform, hero]) reset(entity);
  }
}
