function editDistance(left: string, right: string): number {
  let previous = Array.from({ length: right.length + 1 }, (_, index) => index);
  for (let i = 0; i < left.length; i += 1) {
    const row = [i + 1];
    for (let j = 0; j < right.length; j += 1) {
      row.push(
        Math.min(row[j] + 1, previous[j + 1] + 1, previous[j] + (left[i] === right[j] ? 0 : 1)),
      );
    }
    previous = row;
  }
  return previous[right.length];
}

export function nearestField(key: string, fields: readonly string[]): string | undefined {
  let nearest: string | undefined;
  let best = 3;
  for (const field of fields) {
    if (Math.abs(field.length - key.length) < best) {
      const distance = editDistance(key, field);
      if (distance < best) {
        nearest = field;
        best = distance;
      }
    }
  }
  return nearest;
}
