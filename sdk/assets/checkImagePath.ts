export function isProjectFilePath(path: string): boolean {
  return (
    path.startsWith('assets/') &&
    !['#', ':', '\\', '\0'].some((character) => path.includes(character)) &&
    !path.split('/').some((part) => part === '' || part === '.' || part === '..')
  );
}

export function checkImagePath(property: string, path: unknown): string {
  if (
    typeof path !== 'string' ||
    !isProjectFilePath(path) ||
    !/\/[^/]+\.(png|jpg|jpeg)$/i.test(path)
  ) {
    throw new Error(
      `${property} needs a PNG or JPEG path, such as assets/images/hero.png. It got ${JSON.stringify(path)}.`,
    );
  }
  return path;
}
