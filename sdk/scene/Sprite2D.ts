import { Color } from '../math/Color';

export type Shape2D = 'quad' | 'circle' | 'ring' | 'diamond' | 'triangle';

export class Sprite2D {
  declare private readonly engineDataBrand: void;

  public color: Color;

  public emissive: number;

  public shape: Shape2D;

  public visible: boolean;

  constructor(init?: { color?: Color; emissive?: number; shape?: Shape2D; visible?: boolean }) {
    this.color = init?.color ? init.color.clone() : Color.White.clone();
    this.emissive = init?.emissive ?? 1.0;
    this.shape = init?.shape ?? 'quad';
    this.visible = init?.visible ?? true;
  }
}
