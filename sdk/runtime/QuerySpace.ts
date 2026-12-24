/** The parts of a physics query that depend on the dimension. */
export interface QuerySpace<Vector, Numbers extends readonly number[], Shape> {
  /** The key of the request in `__phiPhysics`. */
  readonly dimension: '2d' | '3d';
  readonly service: 'Physics' | 'Physics2D';
  readonly directionExample: string;
  checkVector(value: Vector, field: string): void;
  checkShape(shape: Shape, field: string): void;
  numbersOf(vector: Vector): Numbers;
  vectorOf(numbers: Numbers): Vector;
  writeShape(shape: Shape): object;
}

/** The vector parts of a wire dimension that the queries and the character moves share. */
export type VectorSpace<Vector, Numbers extends readonly number[]> = Pick<
  QuerySpace<Vector, Numbers, never>,
  'dimension' | 'checkVector' | 'numbersOf' | 'vectorOf'
>;
