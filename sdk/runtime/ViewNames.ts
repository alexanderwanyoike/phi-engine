let layers: readonly string[] | null = null;
let textures: readonly string[] | null = null;

export function syncViewNames(
  viewLayers: readonly string[],
  renderTextures: readonly string[],
): void {
  layers = viewLayers;
  textures = renderTextures;
}

function checkName(
  property: string,
  value: unknown,
  known: readonly string[] | null,
  example: string,
): void {
  if (
    typeof value !== 'string' ||
    value.length === 0 ||
    (known !== null && !known.includes(value))
  ) {
    const names = known === null ? '' : ` Known names: ${JSON.stringify(known)}.`;
    throw new Error(
      `${property} needs a project name, such as ${JSON.stringify(known?.[0] ?? example)}. It got ${JSON.stringify(value)}.${names}`,
    );
  }
}

export function checkViewLayerName(property: string, value: unknown): void {
  checkName(property, value, layers, 'default');
}

export function checkRenderTextureName(property: string, value: unknown): void {
  checkName(property, value, textures, 'map');
}
