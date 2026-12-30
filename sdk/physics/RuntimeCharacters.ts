import type { CharacterSpace } from '../runtime/CharacterSpace';
import type { EngineOutputBus } from '../runtime/EngineOutputBus';
import type { CharacterMovement } from '../runtime/moveCharacter';
import type { Entity } from '../scene/Entity';
import type { CharacterBodyOptions } from './CharacterBodyOptions';

/**
 * Moves the characters of both dimensions. It is apart from the physics services, because they
 * import the character classes for their dimension checks.
 */
export class RuntimeCharacters {
  private bus: EngineOutputBus | null = null;

  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  move<Vector, Numbers extends readonly number[]>(
    space: CharacterSpace<Vector, Numbers>,
    entity: Entity,
    velocity: Vector,
    settings: Required<CharacterBodyOptions>,
  ): CharacterMovement<Vector> {
    if (!this.bus) throw new Error(`${space.call} needs an active physics script phase.`);
    return this.bus.moveCharacter(space, entity, velocity, settings);
  }
}

export const runtimeCharacters = new RuntimeCharacters();
