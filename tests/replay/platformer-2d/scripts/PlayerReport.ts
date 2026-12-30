import { Vector2 } from 'phi-engine/math';
import { CharacterBody2D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';
import { PlatformPlayer } from './PlatformPlayer';

/**
 * Writes the contacts of the last move to `Contacts`. Its x is the sum of 1 for the floor, 2 for a
 * wall and 4 for a ceiling, and its y is the count of slide collisions. `Coins` gets the coins.
 */
export class PlayerReport extends Component {
  private readonly solids = ['Floor', 'Platform', 'Wall'];

  override onFixedUpdate(): void {
    const body = this.get(CharacterBody2D);
    if (!body) throw new Error('Expected a 2D character.');
    const flags =
      (body.isOnFloor() ? 1 : 0) + (body.isOnWall() ? 2 : 0) + (body.isOnCeiling() ? 4 : 0);
    const contacts = this.scene.findByName('Contacts');
    if (contacts) contacts.transform2d.position = new Vector2(flags, body.getSlideCollisionCount());
    for (let index = 0; index < body.getSlideCollisionCount(); index += 1) {
      const hit = body.getSlideCollision(index);
      if (!hit || !this.solids.includes(hit.entity.name)) {
        throw new Error(`An unexpected slide collision: ${hit?.entity.name ?? 'none'}.`);
      }
    }
    const coins = this.scene.findByName('Coins');
    const player = this.getComponent(PlatformPlayer);
    if (coins && player) coins.transform2d.x = player.coins;
  }
}
