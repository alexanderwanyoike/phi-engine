/** `ResetPhysicsInterpolation` in `phi_scene` names the same bodies in its error. */
export function refusedResetError(
  service: 'Physics' | 'Physics2D',
  dimension: '2D' | '3D',
  id: number,
): RangeError {
  return new RangeError(
    `${service}.resetPhysicsInterpolation needs a moving root ${dimension} body, ` +
      `a ${dimension} character below a parent or a dynamic ${dimension} body on an enabled joint. ` +
      `It got entity ${id}.`,
  );
}
