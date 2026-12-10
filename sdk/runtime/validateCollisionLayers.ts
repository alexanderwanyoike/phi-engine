import { describeOption } from './describeOption';
import type { ColliderLayerOptions } from '../physics/ColliderLayerOptions';

export function validateNames(
  value: unknown,
  field: string,
  allowed: readonly string[],
  required = false,
): void {
  if (value === undefined && !required) return;
  if (!Array.isArray(value)) {
    const example = JSON.stringify(allowed[0]);
    throw new Error(
      `${field} must be a list of layer names, such as [${example}]. It got ${describeOption(value)}.`,
    );
  }
  const names: readonly unknown[] = value;
  for (let index = 0; index < names.length; index += 1) {
    const name = names[index];
    if (typeof name !== 'string' || !allowed.includes(name)) {
      const example = JSON.stringify(allowed[0]);
      throw new Error(
        `${field}[${index}] must be a layer from phi.toml, such as ${example}. It got ${describeOption(name)}.`,
      );
    }
  }
}

function validateLayerFields(
  options: ColliderLayerOptions,
  field: string,
  allowed: readonly string[],
  required: boolean,
): void {
  validateNames(options.layers, `${field}.layers`, allowed, required);
  if (options.mask !== null) validateNames(options.mask, `${field}.mask`, allowed, required);
}

export function validateCollisionLayers(
  options: ColliderLayerOptions | undefined,
  field: string,
  allowed: readonly string[],
): void {
  if (options === undefined) return;
  const input: unknown = options;
  if (input === null || typeof input !== 'object' || Array.isArray(input)) {
    throw new Error(`${field} must be an object, such as {}. It got ${describeOption(input)}.`);
  }
  validateLayerFields(options, field, allowed, false);
}

export function validateColliderLayers(
  collider: Required<ColliderLayerOptions>,
  field: string,
  allowed: readonly string[],
): void {
  validateLayerFields(collider, field, allowed, true);
}
