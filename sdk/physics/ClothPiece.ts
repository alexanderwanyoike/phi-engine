import type { ModelPath } from '../assets/ModelPath';
import { checkRequiredOptions } from '../runtime/checkOptions';
import { describeOption } from '../runtime/describeOption';
import { createClothPiece } from '../runtime/internal';
import { nearestField } from '../runtime/nearestField';
import type { ClothChange, ClothLink, ClothWireKey } from './ClothLink';
import type { ClothName } from './ClothName';
import type { ClothPatch } from './ClothPatch';

const FIELDS = ['stretchStiffness', 'bendStiffness', 'damping', 'mass', 'mask'] as const;

const WIRE: Record<(typeof FIELDS)[number], ClothWireKey> = {
  stretchStiffness: 'stretch_stiffness',
  bendStiffness: 'bend_stiffness',
  damping: 'damping',
  mass: 'mass',
  mask: 'mask',
};

const RANGES: Record<
  Exclude<(typeof FIELDS)[number], 'mask'>,
  [(value: number) => boolean, string]
> = {
  stretchStiffness: [(value) => value > 0 && value <= 1, 'a stretchStiffness above 0 up to 1'],
  bendStiffness: [(value) => value > 0 && value <= 1, 'a bendStiffness above 0 up to 1'],
  damping: [(value) => value >= 0 && Number.isFinite(value), 'a damping of 0 or more'],
  mass: [(value) => value > 0 && Number.isFinite(value), 'a mass above 0 in kilograms'],
};

function typeOf(value: unknown): string {
  return value === null ? 'null' : typeof value;
}

/**
 * A piece of cloth of a physics rig. Get it with `rig.cloth(name)`. A change goes to Rust at the
 * end of the script phase, and the getters read the state from the start of the phase.
 */
export class ClothPiece<M extends ModelPath = ModelPath> {
  /** The name of the piece in the `cloth` list of the rig. */
  readonly name: ClothName<M>;

  readonly #link: ClothLink;

  private constructor(name: ClothName<M>, link: ClothLink) {
    this.name = name;
    this.#link = link;
  }

  /** @hidden */
  static [createClothPiece]<M extends ModelPath>(
    name: ClothName<M>,
    link: ClothLink,
  ): ClothPiece<M> {
    return new ClothPiece<M>(name, link);
  }

  /** `false` while the piece is off. Each write sends a change, also of the same value. */
  get enabled(): boolean {
    return this.#link.enabled();
  }

  set enabled(value: boolean) {
    if (typeof value !== 'boolean') {
      throw new TypeError(`ClothPiece.enabled needs a boolean. It got ${typeOf(value)}.`);
    }
    this.#link.send({ enabled: value });
  }

  /** Changes the values and keeps the particles where they are. An empty patch changes nothing. */
  set(patch: ClothPatch): void {
    checkRequiredOptions('ClothPiece.set', patch, FIELDS, '{ stretchStiffness: 0.5 }');
    const set: NonNullable<ClothChange['set']> = {};
    for (const field of FIELDS) {
      const value: unknown = patch[field];
      if (value !== undefined) {
        set[WIRE[field]] = field === 'mask' ? this.#mask(value) : ClothPiece.#number(field, value);
      }
    }
    if (Object.keys(set).length > 0) this.#link.send({ set });
  }

  /** Gives the piece the values of the rig file again. */
  reset(): void {
    this.#link.send({ reset: true });
  }

  static #number(field: keyof typeof RANGES, value: unknown): number {
    if (typeof value !== 'number') {
      throw new TypeError(`ClothPiece.set needs ${field} as a number. It got ${typeOf(value)}.`);
    }
    const [valid, wanted] = RANGES[field];
    if (!valid(value)) {
      throw new RangeError(`ClothPiece.set needs ${wanted}. It got ${String(value)}.`);
    }
    return value;
  }

  #mask(value: unknown): readonly string[] {
    if (!Array.isArray(value)) {
      throw new TypeError(
        `ClothPiece.set needs mask as an array of layer names. It got ${typeOf(value)}.`,
      );
    }
    const layers = this.#link.layers();
    const names: readonly unknown[] = value;
    const index = names.findIndex((name) => typeof name !== 'string' || !layers.includes(name));
    if (index !== -1) {
      const name = names[index];
      const near = typeof name === 'string' ? nearestField(name, layers) : undefined;
      const hint = near
        ? `Did you mean ${near}?`
        : `The layers of phi.toml are ${layers.join(', ')}.`;
      const shown = typeof name === 'string' ? name : describeOption(name);
      throw new RangeError(`ClothPiece.set has an unknown layer ${shown}. ${hint}`);
    }
    // A copy, so a later change of the array of the script cannot skip the checks.
    return [...names] as string[];
  }
}
