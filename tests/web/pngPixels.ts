import type { Page } from '@playwright/test';

/**
 * Captures the pixels that the game draws in the canvas, without the locator stability check
 * across animation frames. The loader draws its focus outline inside the edge of the focused
 * canvas, and that outline is part of the page, not of the game picture.
 */
export const captureCanvas = async (page: Page): Promise<Buffer> => {
  const clip = await page.locator('canvas').boundingBox();
  if (!clip) throw new Error('the game canvas is not visible');
  return page.screenshot({ clip, style: 'canvas { outline: none !important; }' });
};

/** The RGBA pixels of a picture, row by row. */
export interface Pixels {
  width: number;
  height: number;
  data: Buffer;
}

/** Decodes a PNG picture in the page, because Node has no PNG decoder. */
export const decodePng = async (page: Page, png: Buffer): Promise<Pixels> => {
  const { width, height, rgba } = await page.evaluate(async (encoded) => {
    const bytes = Uint8Array.from(atob(encoded), (value) => value.charCodeAt(0));
    const bitmap = await createImageBitmap(new Blob([bytes], { type: 'image/png' }));
    const context = new OffscreenCanvas(bitmap.width, bitmap.height).getContext('2d');
    if (!context) {
      throw new Error('no 2D context');
    }
    context.drawImage(bitmap, 0, 0);
    const { data } = context.getImageData(0, 0, bitmap.width, bitmap.height);
    // String.fromCharCode takes each byte as an argument, so it gets the bytes in parts.
    const parts: string[] = [];
    for (let start = 0; start < data.length; start += 0x8000) {
      parts.push(String.fromCharCode(...data.subarray(start, start + 0x8000)));
    }
    return { width: bitmap.width, height: bitmap.height, rgba: btoa(parts.join('')) };
  }, png.toString('base64'));
  return { width, height, data: Buffer.from(rgba, 'base64') };
};

/** The RGB values at the point of the picture, with u and v from 0 to 1. */
export const sample = ({ width, height, data }: Pixels, u: number, v: number): number[] => {
  const offset = (Math.floor(v * height) * width + Math.floor(u * width)) * 4;
  return Array.from(data.subarray(offset, offset + 3));
};

/** The number of different RGB colours in the picture. */
export const colourCount = ({ data }: Pixels): number => {
  const colours = new Set<number>();
  for (let i = 0; i < data.length; i += 4) {
    colours.add(data.readUIntBE(i, 3));
  }
  return colours.size;
};
