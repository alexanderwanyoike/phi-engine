import type { Entity } from '../scene/Entity';
import type { CharacterSpace } from '../runtime/CharacterSpace';
import type { CharacterMovement, SlideHit } from '../runtime/moveCharacter';
import type { CharacterBodyOptions } from './CharacterBodyOptions';
import { runtimeCharacters } from './RuntimeCharacters';

/** The owner and the last move of a character. `CharacterBody2D` and `CharacterBody3D` share it. */
export class CharacterMotion<
  Vector extends { clone(): Vector },
  Numbers extends readonly number[],
> {
  #owner: Entity | null = null;

  #movement: CharacterMovement<Vector> | null = null;

  constructor(private readonly space: CharacterSpace<Vector, Numbers>) {}

  bind(owner: Entity): void {
    this.#owner = owner;
  }

  /** Moves the owner and gives the velocity after the move. */
  slide(velocity: Vector, settings: Required<CharacterBodyOptions>): Vector {
    if (!this.#owner?.isAlive) {
      throw new Error(`${this.space.call} needs a live character.`);
    }
    const movement = runtimeCharacters.move(this.space, this.#owner, velocity, settings);
    this.space.transform(this.#owner).position = movement.position;
    this.#movement = movement;
    return movement.velocity;
  }

  onFloor(): boolean {
    return this.#movement?.floorNormal != null;
  }

  onWall(): boolean {
    return this.#movement?.wallNormal != null;
  }

  onCeiling(): boolean {
    return this.#movement?.onCeiling ?? false;
  }

  floorNormal(): Vector {
    return this.#movement?.floorNormal?.clone() ?? this.space.zero();
  }

  wallNormal(): Vector {
    return this.#movement?.wallNormal?.clone() ?? this.space.zero();
  }

  collisionCount(): number {
    return this.#movement?.collisions.length ?? 0;
  }

  collision(index: number): SlideHit<Vector> | null {
    const hit = this.#movement?.collisions[index];
    return hit
      ? { entity: hit.entity, point: hit.point.clone(), normal: hit.normal.clone() }
      : null;
  }
}
