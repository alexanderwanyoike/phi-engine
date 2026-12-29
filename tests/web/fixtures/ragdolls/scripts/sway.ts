/** The step in which each drone breaks the hinge of its panel. */
export const BREAK_STEP = 120;

/** Goes to the side for 30 steps and back for 30 steps, by exact steps of 1/64. */
export function sway(step: number): number {
  const phase = step % 60;
  return (phase < 30 ? phase : 60 - phase) / 64;
}
