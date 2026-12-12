/** The layers of a model. Each layer moves its bones and all the bones below them. */
export interface LayerOptions<L extends string> {
  layers: Record<L, { bones: readonly string[] }>;
}
