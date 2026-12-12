/** The layers of a model. Each layer moves its bones and all the bones below them. */
export interface LayerOptions<L extends string> {
  layers: Record<L, { bones: readonly string[] }>;
}

export type LayerBones = Readonly<Record<string, readonly string[]>>;

/** Checks the layers of Animator.of and gives a frozen copy of their bones. */
export function readLayers(options: unknown): LayerBones {
  if (options === undefined) return Object.freeze({});
  const layers: unknown =
    typeof options === 'object' && options !== null
      ? (options as { layers?: unknown }).layers
      : undefined;
  if (typeof layers !== 'object' || layers === null) {
    throw new TypeError(
      "Animator.of needs the layers in an object, such as { layers: { upperBody: { bones: ['Spine01'] } } }.",
    );
  }
  const result: Record<string, readonly string[]> = {};
  for (const [name, layer] of Object.entries(layers as Record<string, unknown>)) {
    if (name === '') throw new Error('A layer needs a name, such as upperBody.');
    const bones: unknown =
      typeof layer === 'object' && layer !== null
        ? (layer as { bones?: unknown }).bones
        : undefined;
    if (!Array.isArray(bones) || bones.length === 0) {
      throw new Error(`The layer ${name} needs one bone or more, such as ['Spine01'].`);
    }
    for (const bone of bones as unknown[]) {
      if (typeof bone !== 'string' || bone === '') {
        throw new TypeError(
          `The layer ${name} needs bone names, such as ['Spine01']. It got ${String(bone)}.`,
        );
      }
    }
    result[name] = Object.freeze([...(bones as string[])]);
  }
  return Object.freeze(result);
}
