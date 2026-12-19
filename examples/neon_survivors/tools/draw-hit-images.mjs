// Draws the particle images of hit-burst.vfx: the shape, soft halo and hot core of a Neon
// sprite, with the formulas of crates/phi_render_wgpu/src/shaders/sprite2d.wesl.
// Run from the repository root with Node 22.2 or later (for zlib.crc32):
// node examples/neon_survivors/tools/draw-hit-images.mjs
import { Buffer } from 'node:buffer';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { crc32, deflateSync } from 'node:zlib';

const SIZE = 128;
// The core is this many times the body. hit-burst.vfx multiplies its emissive values by it.
const CORE_PEAK = 1.45;
const FOLDER = join(import.meta.dirname, '../assets/effects');

const DISTANCE = {
  circle: (x, y) => Math.hypot(x, y) - 0.82,
  ring: (x, y) => Math.abs(Math.hypot(x, y) - 0.68) - 0.11,
  diamond: (x, y) => (Math.abs(x) + Math.abs(y)) * 0.7071 - 0.58,
};

function smoothstep(edge0, edge1, value) {
  const t = Math.min(Math.max((value - edge0) / (edge1 - edge0), 0), 1);
  return t * t * (3 - 2 * t);
}

// The images are sRGB, as the engine reads colour images.
function toSrgb(linear) {
  const v = Math.min(Math.max(linear, 0), 1);
  return v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055;
}

function chunk(type, data) {
  const length = Buffer.alloc(4);
  length.writeUInt32BE(data.length);
  const body = Buffer.concat([Buffer.from(type, 'latin1'), data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(body));
  return Buffer.concat([length, body, crc]);
}

function png(rows) {
  const header = Buffer.alloc(13);
  header.writeUInt32BE(SIZE, 0);
  header.writeUInt32BE(SIZE, 4);
  // 8 bits a channel, RGBA, no interlace.
  header.set([8, 6, 0, 0, 0], 8);
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', header),
    chunk('IDAT', deflateSync(rows, { level: 9 })),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}

function draw(distance) {
  const stride = SIZE * 4 + 1;
  const rows = Buffer.alloc(SIZE * stride);
  const aa = (2 / SIZE) * 1.5;
  for (let j = 0; j < SIZE; j += 1) {
    for (let i = 0; i < SIZE; i += 1) {
      const x = ((i + 0.5) / SIZE) * 2 - 1;
      const y = 1 - ((j + 0.5) / SIZE) * 2;
      const d = distance(x, y);
      const fill = 1 - smoothstep(-aa, aa, d);
      const edgeFade = 1 - smoothstep(0.7, 0.98, Math.max(Math.abs(x), Math.abs(y)));
      // The emissive values of the effect are above 2.8, so the sprite halo factor is at its
      // limit of 2.
      const halo = Math.exp(-Math.max(d, 0) * 7.5) * 0.28 * edgeFade * 2;
      const alpha = Math.min(fill + halo, 1);
      const inner = smoothstep(0, -0.38, d);
      const level = Math.round(toSrgb((1 + (CORE_PEAK - 1) * inner) / CORE_PEAK) * 255);
      rows.set([level, level, level, Math.round(alpha * 255)], j * stride + 1 + i * 4);
    }
  }
  return png(rows);
}

Object.entries(DISTANCE).forEach(([shape, distance]) => {
  writeFileSync(join(FOLDER, `hit-${shape}.png`), draw(distance));
});
