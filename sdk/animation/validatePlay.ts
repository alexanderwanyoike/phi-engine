export function nonnegativeF32(value: number): boolean {
  return Number.isFinite(value) && value >= 0 && Number.isFinite(Math.fround(value));
}

export function checkAnimationNumber(value: number, field: 'speed' | 'crossfade'): void {
  if (nonnegativeF32(value)) return;
  const example =
    field === 'speed'
      ? 'a speed of 0 or more, such as 1.2'
      : 'a crossfade of 0 seconds or more, such as 0.1';
  throw new RangeError(`Animator.play needs ${example}. It got ${value}.`);
}

export function checkAnimationTime(value: number, length: number, clip: string): void {
  if (nonnegativeF32(value) && Math.fround(value) <= Math.fround(length)) return;
  throw new RangeError(
    `Animator.play needs a time from 0 to ${length} seconds for ${clip}, such as 0. It got ${value}.`,
  );
}

export function checkBinding(
  targets: readonly string[],
  tracks: Readonly<Record<string, string>>,
  clip: string,
  file: string,
  model: string,
): void {
  const counts = new Map<string, number>();
  for (const id of targets) counts.set(id, (counts.get(id) ?? 0) + 1);
  let matched = false;
  for (const [id, path] of Object.entries(tracks)) {
    const count = counts.get(id) ?? 0;
    if (count > 1) {
      throw new Error(`Animator.play found ambiguous path ${path} for clip ${clip} in ${model}.`);
    }
    matched ||= count === 1;
  }
  if (!matched) {
    throw new Error(`Animator.play found no track of ${clip} in ${file} that matches ${model}.`);
  }
}
