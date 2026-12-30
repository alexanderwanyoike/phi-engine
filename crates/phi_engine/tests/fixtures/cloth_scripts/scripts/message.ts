/** The error of a call as `Name: message`, or `no error`. */
export function message(call: () => unknown): string {
  try {
    call();
    return 'no error';
  } catch (error) {
    return `${(error as Error).name}: ${(error as Error).message}`;
  }
}
