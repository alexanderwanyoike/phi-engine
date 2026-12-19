// Rust keeps these numbers as f32, so a finite double above the f32 limit is not finite there.
export function isFiniteF32(value: number): boolean {
  return Number.isFinite(value) && Number.isFinite(Math.fround(value));
}
