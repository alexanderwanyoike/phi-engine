import type { CharacterBodyOptions } from './CharacterBodyOptions';

/** The movement limits of a 3D character. */
export class CharacterBody3D {
  declare private readonly engineDataBrand: void;

  public floorMaxAngle: number;

  public floorSnapLength: number;

  public safeMargin: number;

  public maxStepHeight: number;

  public minStepWidth: number;

  constructor(init?: CharacterBodyOptions) {
    this.floorMaxAngle = init?.floorMaxAngle ?? Math.PI / 4;
    this.floorSnapLength = init?.floorSnapLength ?? 0.1;
    this.safeMargin = init?.safeMargin ?? 0.01;
    this.maxStepHeight = init?.maxStepHeight ?? 0.3;
    this.minStepWidth = init?.minStepWidth ?? 0.1;
  }
}
