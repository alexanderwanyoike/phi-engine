/** The error for a `call`, such as `Settings.save()`, that a script makes outside a game step. */
export function stepError(call: string): Error {
  return new Error(`Use ${call} during a game step, such as in onStart().`);
}
