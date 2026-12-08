import type { ColliderLayerOptions } from '../physics/ColliderLayerOptions';

function validateNames(
  value: unknown,
  field: string,
  allowed: readonly string[],
  required = false,
): void {
  if (value === undefined && !required) return;
  const example = JSON.stringify(allowed[0]);
  if (!Array.isArray(value)) {
    throw new Error(
      `${field} must be a list of layer names, such as [${example}]. It got ${JSON.stringify(value)}.`,
    );
  }
  const names: readonly unknown[] = value;
  for (const [index, name] of names.entries()) {
    if (typeof name !== 'string' || !allowed.includes(name)) {
      throw new Error(
        `${field}[${index}] must be a layer from phi.toml, such as ${example}. It got ${JSON.stringify(name)}.`,
      );
    }
  }
}

export function validateCollisionLayers(
  options: ColliderLayerOptions | undefined,
  field: string,
  allowed: readonly string[],
): void {
  if (options === undefined) return;
  const input: unknown = options;
  if (input === null || typeof input !== 'object' || Array.isArray(input)) {
    throw new Error(`${field} must be an object, such as {}. It got ${JSON.stringify(input)}.`);
  }
  const { layers, mask } = options;
  validateNames(layers, `${field}.layers`, allowed);
  if (mask !== null) validateNames(mask, `${field}.mask`, allowed);
}

export function validateColliderLayers(
  collider: Required<ColliderLayerOptions>,
  field: string,
  allowed: readonly string[],
): void {
  validateNames(collider.layers, `${field}.layers`, allowed, true);
  if (collider.mask !== null) validateNames(collider.mask, `${field}.mask`, allowed, true);
}
