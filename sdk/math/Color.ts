export class Color {
  public r: number;

  public g: number;

  public b: number;

  public a: number;

  constructor(r = 1, g = 1, b = 1, a = 1) {
    this.r = r;
    this.g = g;
    this.b = b;
    this.a = a;
  }

  static readonly White = Object.freeze(new Color(1, 1, 1, 1));

  static readonly Black = Object.freeze(new Color(0, 0, 0, 1));

  withAlpha(a: number): Color {
    return new Color(this.r, this.g, this.b, a);
  }

  clone(): Color {
    return new Color(this.r, this.g, this.b, this.a);
  }

  toArray(): [number, number, number, number] {
    return [this.r, this.g, this.b, this.a];
  }
}
