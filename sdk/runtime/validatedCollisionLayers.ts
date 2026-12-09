import type { ColliderLayerOptions } from '../physics/ColliderLayerOptions';

function validateNames(value: unknown, field: string, allowed: readonly string[]): void {
  if (value === undefined) return;
  const example = JSON.stringify(allowed[0]);
  if (!Array.isArray(value)) {
    throw new Error(
      `this.scene.spawn ${field} must be a list of layer names, such as [${example}]. It got ${JSON.stringify(value)}.`,
    );
  }
  const names: readonly unknown[] = value;
  for (const [index, name] of names.entries()) {
    if (typeof name !== 'string' || !allowed.includes(name)) {
      throw new Error(
        `this.scene.spawn ${field}[${index}] must be a layer from phi.toml, such as ${example}. It got ${JSON.stringify(name)}.`,
      );
    }
  }
}

export function validatedCollisionLayers(
  options: ColliderLayerOptions | undefined,
  field: string,
  allowed: readonly string[],
): ColliderLayerOptions | undefined {
  if (options === undefined) return undefined;
  const input: unknown = options;
  if (input === null || typeof input !== 'object' || Array.isArray(input)) {
    throw new Error(
      `this.scene.spawn ${field} must be an object, such as {}. It got ${JSON.stringify(input)}.`,
    );
  }
  const { layers, mask } = options;
  validateNames(layers, `${field}.layers`, allowed);
  validateNames(mask, `${field}.mask`, allowed);
  return { layers: layers?.slice(), mask: mask?.slice() };
}
