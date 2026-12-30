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

  /**
   * @deprecated A game defines its own colours, such as `new Color(0.06, 0.94, 1, 1)`.
   * The next minor release removes this name.
   */
  static readonly NEON_CYAN = Object.freeze(new Color(0.06, 0.94, 1.0, 1.0));

  /**
   * @deprecated A game defines its own colours, such as `new Color(1, 0.1, 0.66, 1)`.
   * The next minor release removes this name.
   */
  static readonly NEON_MAGENTA = Object.freeze(new Color(1.0, 0.1, 0.66, 1.0));

  /**
   * @deprecated A game defines its own colours, such as `new Color(1, 0.38, 0.06, 1)`.
   * The next minor release removes this name.
   */
  static readonly NEON_ORANGE = Object.freeze(new Color(1.0, 0.38, 0.06, 1.0));

  /**
   * @deprecated A game defines its own colours, such as `new Color(0.22, 1, 0.32, 1)`.
   * The next minor release removes this name.
   */
  static readonly NEON_LIME = Object.freeze(new Color(0.22, 1.0, 0.32, 1.0));

  /**
   * @deprecated A game defines its own colours, such as `new Color(1, 0.86, 0.18, 1)`.
   * The next minor release removes this name.
   */
  static readonly NEON_GOLD = Object.freeze(new Color(1.0, 0.86, 0.18, 1.0));

  /**
   * @deprecated A game defines its own colours, such as `new Color(1, 0.18, 0.28, 1)`.
   * The next minor release removes this name.
   */
  static readonly DANGER_RED = Object.freeze(new Color(1.0, 0.18, 0.28, 1.0));

  /**
   * @deprecated A game defines its own colours, such as `new Color(0.16, 0.2, 0.28, 1)`.
   * The next minor release removes this name.
   */
  static readonly SLATE_METAL = Object.freeze(new Color(0.16, 0.2, 0.28, 1.0));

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
