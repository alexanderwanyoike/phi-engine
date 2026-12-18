/** The frames of an image grid. With no `fps`, the frames play once over the life. */
export interface ParticleFlipbook {
  readonly columns: number;
  readonly rows: number;
  readonly frames?: number;
  readonly fps?: number;
  readonly startFrame?: number;
  readonly randomStart?: boolean;
}
