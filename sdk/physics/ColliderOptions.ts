/** Fields shared by colliders in both dimensions. */
export interface ColliderOptions {
  sensor?: boolean;
  friction?: number;
  restitution?: number;
  density?: number;
  layers?: readonly string[];
  mask?: readonly string[] | null;
  contactEvents?: boolean;
}
