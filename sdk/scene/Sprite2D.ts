import type { ImagePath } from '../assets/ImagePath';
import { Color } from '../math/Color';
import { imageSize } from '../runtime/ImageSizes';
import {
  bindDataOwner,
  DATA_SPRITE,
  fromSpriteSnapshot,
  markDataDirty,
  rawColor,
  watchEntityData,
} from '../runtime/internal';
import type { ImageFilter } from './ImageFilter';
import type { ImageRegion } from './ImageRegion';

interface DataOwner {
  [markDataDirty](mask: number): void;
  [watchEntityData](): void;
}

type SpriteImage = [ImagePath, null][number];

export type Shape2D = 'quad' | 'circle' | 'ring' | 'diamond' | 'triangle';

export type Sprite2DOptions = Partial<
  Pick<Sprite2D, 'color' | 'emissive' | 'shape' | 'visible' | 'image' | 'region' | 'filter'>
>;

function checkedImage(path: unknown): string | null {
  if (path === null) return null;
  if (
    typeof path !== 'string' ||
    !path.startsWith('assets/') ||
    !/\/[^/]+\.(png|jpg|jpeg)$/i.test(path) ||
    ['#', ':', '\\', '\0'].some((character) => path.includes(character)) ||
    path.split('/').some((part) => part === '' || part === '.' || part === '..')
  ) {
    throw new Error(
      `Sprite2D.image needs a PNG or JPEG path, such as assets/images/hero.png. It got ${JSON.stringify(path)}.`,
    );
  }
  return path;
}

function checkRegion(region: ImageRegion, image: string | null, requireReady = true): ImageRegion {
  const rect =
    region !== null && typeof region === 'object'
      ? { x: region.x, y: region.y, width: region.width, height: region.height }
      : null;
  if (
    !rect ||
    !image ||
    ![rect.x, rect.y, rect.width, rect.height].every(
      (value) => Number.isInteger(value) && value >= 0 && value <= 0xffffffff,
    ) ||
    rect.width === 0 ||
    rect.height === 0 ||
    rect.x + rect.width > 0xffffffff ||
    rect.y + rect.height > 0xffffffff
  ) {
    throw new RangeError(
      `Sprite2D.region needs an image and a positive pixel rectangle, such as { x: 0, y: 0, width: 16, height: 16 }. It got ${JSON.stringify(region)}.`,
    );
  }
  const size = imageSize(image);
  if (requireReady && !size) {
    throw new RangeError(
      `Sprite2D.region needs a loaded image, such as assets/images/hero.png. Image ${image} has no size yet.`,
    );
  }
  if (size && (rect.x + rect.width > size[0] || rect.y + rect.height > size[1])) {
    throw new RangeError(
      `Sprite2D.region must fit image ${image} (${size[0]} x ${size[1]}), such as { x: 0, y: 0, width: 1, height: 1 }. It got ${JSON.stringify(region)}.`,
    );
  }
  return Object.freeze(rect);
}

export class Sprite2D {
  declare private readonly engineDataBrand: void;

  #owner: DataOwner | null = null;

  #color: Color;

  #emissive: number;

  #visible: boolean;

  private currentShape: Shape2D = 'quad';

  private currentImage: string | null = null;

  private currentRegion: ImageRegion | null = null;

  private currentFilter: ImageFilter = 'smooth';

  constructor(init?: Sprite2DOptions) {
    this.#color = init?.color ? init.color.clone() : Color.White.clone();
    this.#emissive = init?.emissive ?? 1.0;
    this.#visible = init?.visible ?? true;
    this.shape = init?.shape ?? 'quad';
    this.image = init?.image ?? null;
    this.region = init?.region ?? null;
    this.filter = init?.filter ?? 'smooth';
  }

  [bindDataOwner](owner: DataOwner | null): void {
    this.#owner = owner;
  }

  get [rawColor](): Color {
    return this.#color;
  }

  get color(): Color {
    this.#owner?.[watchEntityData]();
    return this.#color;
  }

  set color(value: Color) {
    const prev = this.#color;
    this.#color = value;
    if (
      !value ||
      !prev ||
      value.r !== prev.r ||
      value.g !== prev.g ||
      value.b !== prev.b ||
      value.a !== prev.a
    ) {
      this.#owner?.[markDataDirty](DATA_SPRITE);
    }
  }

  get emissive(): number {
    return this.#emissive;
  }

  set emissive(value: number) {
    if (value !== this.#emissive) {
      this.#emissive = value;
      this.#owner?.[markDataDirty](DATA_SPRITE);
    }
  }

  get visible(): boolean {
    return this.#visible;
  }

  set visible(value: boolean) {
    if (value !== this.#visible) {
      this.#visible = value;
      this.#owner?.[markDataDirty](DATA_SPRITE);
    }
  }

  static [fromSpriteSnapshot](init: Sprite2DOptions): Sprite2D {
    const sprite = new Sprite2D({ ...init, region: null });
    const region = init.region ?? null;
    // A scene can still name a failed image. Keep its region in the script snapshot.
    sprite.currentRegion = region === null ? null : checkRegion(region, sprite.currentImage, false);
    return sprite;
  }

  get shape(): Shape2D {
    return this.currentShape;
  }

  set shape(shape: Shape2D) {
    if (this.currentImage !== null && shape !== 'quad') {
      throw new Error(`Sprite2D.shape needs quad for an image sprite. It got ${shape}.`);
    }
    if (shape !== this.currentShape) {
      this.currentShape = shape;
      this.#owner?.[markDataDirty](DATA_SPRITE);
    }
  }

  get image(): SpriteImage {
    return this.currentImage as SpriteImage;
  }

  set image(path: SpriteImage) {
    const checked = checkedImage(path);
    if (checked !== null && this.shape !== 'quad') {
      throw new Error(`Sprite2D.image needs shape quad. It got ${this.shape} for ${checked}.`);
    }
    if (this.currentRegion !== null && checked !== this.currentImage) {
      checkRegion(this.currentRegion, checked);
    }
    if (checked !== this.currentImage) {
      this.currentImage = checked;
      this.#owner?.[markDataDirty](DATA_SPRITE);
    }
  }

  get region(): ImageRegion | null {
    return this.currentRegion;
  }

  set region(region: ImageRegion | null) {
    const next = region === null ? null : checkRegion(region, this.currentImage);
    const prev = this.currentRegion;
    if (
      prev !== next &&
      !(
        prev !== null &&
        next !== null &&
        prev.x === next.x &&
        prev.y === next.y &&
        prev.width === next.width &&
        prev.height === next.height
      )
    ) {
      this.currentRegion = next;
      this.#owner?.[markDataDirty](DATA_SPRITE);
    }
  }

  get filter(): ImageFilter {
    return this.currentFilter;
  }

  set filter(filter: ImageFilter) {
    if (filter !== 'smooth' && filter !== 'pixelated') {
      throw new Error(`Sprite2D.filter needs smooth or pixelated. It got ${String(filter)}.`);
    }
    if (filter !== this.currentFilter) {
      this.currentFilter = filter;
      this.#owner?.[markDataDirty](DATA_SPRITE);
    }
  }
}
