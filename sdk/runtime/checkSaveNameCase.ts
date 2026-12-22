/** Windows and macOS would use one file for two names that differ only in case. */
export function checkSaveNameCase(name: string, existing: readonly string[]): void {
  if (existing.includes(name)) return;
  const other = existing.find((entry) => entry.toLowerCase() === name.toLowerCase());
  if (other !== undefined) {
    throw new Error(
      `The save name '${name}' differs from '${other}' only in upper and lower case. Use '${other}' or a different name.`,
    );
  }
}
