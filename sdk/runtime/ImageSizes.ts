export type ImageSizesWire = Readonly<Record<string, readonly [number, number]>>;

let sizes: ImageSizesWire = {};

export function syncImageSizes(wire: ImageSizesWire): void {
  sizes = wire;
}

export function imageSize(path: string): readonly [number, number] | undefined {
  return sizes[path];
}
