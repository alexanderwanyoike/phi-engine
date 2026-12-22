/** The kind and the text of the error of a call, or `null`. */
export function errorOf(call: () => unknown): string | null {
  try {
    call();
  } catch (error) {
    return String(error);
  }
  return null;
}
