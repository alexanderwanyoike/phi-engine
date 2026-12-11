export function checkImagePath(property: string, path: unknown): string {
  if (
    typeof path !== 'string' ||
    !path.startsWith('assets/') ||
    !/\/[^/]+\.(png|jpg|jpeg)$/i.test(path) ||
    ['#', ':', '\\', '\0'].some((character) => path.includes(character)) ||
    path.split('/').some((part) => part === '' || part === '.' || part === '..')
  ) {
    throw new Error(
      `${property} needs a PNG or JPEG path, such as assets/images/hero.png. It got ${JSON.stringify(path)}.`,
    );
  }
  return path;
}
