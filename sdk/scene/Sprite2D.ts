import type { ImagePath } from '../assets/ImagePath';
import { Color } from '../math/Color';
import { imageSize } from '../runtime/ImageSizes';
import type { ImageFilter } from './ImageFilter';
import type { ImageRegion } from './ImageRegion';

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
  if (
    typeof region !== 'object' ||
    region === null ||
    !image ||
    ![region.x, region.y, region.width, region.height].every(
      (value) => Number.isInteger(value) && value >= 0 && value <= 0xffffffff,
    ) ||
    region.width === 0 ||
    region.height === 0 ||
    region.x + region.width > 0xffffffff ||
    region.y + region.height > 0xffffffff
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
  if (size && (region.x + region.width > size[0] || region.y + region.height > size[1])) {
    throw new RangeError(
      `Sprite2D.region must fit image ${image} (${size[0]} x ${size[1]}), such as { x: 0, y: 0, width: 1, height: 1 }. It got ${JSON.stringify(region)}.`,
    );
  }
  return Object.freeze({ ...region });
}

export class Sprite2D {
  public color: Color;

  public emissive: number;

  public visible: boolean;

  private currentShape: Shape2D = 'quad';

  private currentImage: string | null = null;

  private currentRegion: ImageRegion | null = null;

  private currentFilter: ImageFilter = 'smooth';

  constructor(init?: Sprite2DOptions) {
    this.color = init?.color ? init.color.clone() : Color.White.clone();
    this.emissive = init?.emissive ?? 1.0;
    this.visible = init?.visible ?? true;
    this.shape = init?.shape ?? 'quad';
    this.image = init?.image ?? null;
    // A scene can still name a failed image. Keep its region in the script snapshot.
    const region = init?.region ?? null;
    this.currentRegion = region === null ? null : checkRegion(region, this.currentImage, false);
    this.filter = init?.filter ?? 'smooth';
  }

  get shape(): Shape2D {
    return this.currentShape;
  }

  set shape(shape: Shape2D) {
    if (this.currentImage !== null && shape !== 'quad') {
      throw new Error(`Sprite2D.shape needs quad for an image sprite. It got ${shape}.`);
    }
    this.currentShape = shape;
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
    this.currentImage = checked;
  }

  get region(): ImageRegion | null {
    return this.currentRegion;
  }

  set region(region: ImageRegion | null) {
    this.currentRegion = region === null ? null : checkRegion(region, this.currentImage);
  }

  get filter(): ImageFilter {
    return this.currentFilter;
  }

  set filter(filter: ImageFilter) {
    if (filter !== 'smooth' && filter !== 'pixelated') {
      throw new Error(`Sprite2D.filter needs smooth or pixelated. It got ${String(filter)}.`);
    }
    this.currentFilter = filter;
  }
}
