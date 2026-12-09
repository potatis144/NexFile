import { deflateSync } from "node:zlib";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const outDir = join(here, "..", "src-tauri", "icons");
mkdirSync(outDir, { recursive: true });

const CRC_TABLE = (() => {
  const table = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    table[n] = c >>> 0;
  }
  return table;
})();

function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) c = CRC_TABLE[(c ^ buf[i]) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

function chunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length);
  const tag = Buffer.from(type, "ascii");
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(Buffer.concat([tag, data])));
  return Buffer.concat([len, tag, data, crc]);
}

function encodePng(width, height, rgba) {
  const sig = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(width, 0);
  ihdr.writeUInt32BE(height, 4);
  ihdr[8] = 8;
  ihdr[9] = 6;
  const stride = width * 4 + 1;
  const raw = Buffer.alloc(stride * height);
  for (let y = 0; y < height; y++) rgba.copy(raw, y * stride + 1, y * width * 4, (y + 1) * width * 4);
  return Buffer.concat([
    sig,
    chunk("IHDR", ihdr),
    chunk("IDAT", deflateSync(raw, { level: 9 })),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

const clamp = (v, lo, hi) => (v < lo ? lo : v > hi ? hi : v);
const lerp = (a, b, t) => a + (b - a) * t;

function sdRoundRect(px, py, hx, hy, r) {
  const qx = Math.abs(px) - hx + r;
  const qy = Math.abs(py) - hy + r;
  const ax = Math.max(qx, 0);
  const ay = Math.max(qy, 0);
  return Math.sqrt(ax * ax + ay * ay) + Math.min(Math.max(qx, qy), 0) - r;
}

function sdSegment(px, py, ax, ay, bx, by) {
  const pax = px - ax;
  const pay = py - ay;
  const bax = bx - ax;
  const bay = by - ay;
  const h = clamp((pax * bax + pay * bay) / (bax * bax + bay * bay), 0, 1);
  const dx = pax - bax * h;
  const dy = pay - bay * h;
  return Math.sqrt(dx * dx + dy * dy);
}

function render(size) {
  const ss = 4;
  const w = size * ss;
  const hi = Buffer.alloc(w * w * 4);

  const accent = [0x4c, 0xc2, 0xff];

  for (let y = 0; y < w; y++) {
    for (let x = 0; x < w; x++) {
      const nx = ((x + 0.5) / w) * 2 - 1;
      const ny = ((y + 0.5) / w) * 2 - 1;

      const dRect = sdRoundRect(nx, ny, 0.92, 0.92, 0.26);
      if (dRect > 0.01) continue;

      const t = clamp((ny + 1) / 2, 0, 1);
      let r = lerp(0x1a, 0x0a, t);
      let g = lerp(0x2c, 0x11, t);
      let b = lerp(0x46, 0x1c, t);

      const glow = Math.max(0, 1 - Math.hypot(nx * 0.9, ny * 1.15 + 0.55) / 1.25);
      r += glow * 14;
      g += glow * 18;
      b += glow * 24;

      const glow2 = Math.max(0, 1 - Math.hypot(nx + 0.35, ny - 0.55) / 1.4);
      r += glow2 * accent[0] * 0.09;
      g += glow2 * accent[1] * 0.09;
      b += glow2 * accent[2] * 0.09;

      const edge = clamp(0.5 - Math.abs(dRect) * w * 0.5, 0, 1);
      r += edge * 26;
      g += edge * 30;
      b += edge * 36;

      const half = 0.062;
      const dLeft = sdSegment(nx, ny, -0.38, -0.4, -0.38, 0.4) - half;
      const dRight = sdSegment(nx, ny, 0.38, -0.4, 0.38, 0.4) - half;
      const dDiag = sdSegment(nx, ny, -0.38, -0.4, 0.38, 0.4) - half;

      if (dDiag < 0.01) {
        const a = clamp(0.5 - dDiag * w * 0.5, 0, 1);
        r = lerp(r, accent[0], a * 0.92);
        g = lerp(g, accent[1], a * 0.92);
        b = lerp(b, accent[2], a * 0.92);
      }

      if (Math.min(dLeft, dRight) < 0.01) {
        const a = clamp(0.5 - Math.min(dLeft, dRight) * w * 0.5, 0, 1);
        r = lerp(r, 0xec, a);
        g = lerp(g, 0xf3, a);
        b = lerp(b, 0xff, a);
      }

      const o = (y * w + x) * 4;
      hi[o] = clamp(Math.round(r), 0, 255);
      hi[o + 1] = clamp(Math.round(g), 0, 255);
      hi[o + 2] = clamp(Math.round(b), 0, 255);
      hi[o + 3] = 255;
    }
  }

  const out = Buffer.alloc(size * size * 4);
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      let r = 0;
      let g = 0;
      let b = 0;
      let a = 0;
      for (let sy = 0; sy < ss; sy++) {
        for (let sx = 0; sx < ss; sx++) {
          const o = ((y * ss + sy) * w + (x * ss + sx)) * 4;
          r += hi[o];
          g += hi[o + 1];
          b += hi[o + 2];
          a += hi[o + 3];
        }
      }
      const n = ss * ss;
      const o = (y * size + x) * 4;
      out[o] = Math.round(r / n);
      out[o + 1] = Math.round(g / n);
      out[o + 2] = Math.round(b / n);
      out[o + 3] = Math.round(a / n);
    }
  }
  return out;
}

const pngCache = new Map();
function pngFor(size) {
  if (!pngCache.has(size)) pngCache.set(size, encodePng(size, size, render(size)));
  return pngCache.get(size);
}

for (const size of [16, 24, 32, 48, 64, 128, 256, 512]) {
  if (size === 128) {
    writeFileSync(join(outDir, "128x128.png"), pngFor(128));
    writeFileSync(join(outDir, "128x128@2x.png"), pngFor(256));
  } else if (size === 32) {
    writeFileSync(join(outDir, "32x32.png"), pngFor(32));
  } else if (size === 256) {
    writeFileSync(join(outDir, "icon.png"), pngFor(256));
  }
  if (size === 512) writeFileSync(join(outDir, "Square512x512Logo.png"), pngFor(512));
}

const icoSizes = [16, 24, 32, 48, 64, 128, 256];
const images = icoSizes.map((size) => ({ size, png: pngFor(size) }));
const header = Buffer.alloc(6);
header.writeUInt16LE(0, 0);
header.writeUInt16LE(1, 2);
header.writeUInt16LE(images.length, 4);
const dir = Buffer.alloc(16 * images.length);
let offset = 6 + 16 * images.length;
images.forEach((img, i) => {
  const e = i * 16;
  dir[e] = img.size >= 256 ? 0 : img.size;
  dir[e + 1] = img.size >= 256 ? 0 : img.size;
  dir.writeUInt16LE(1, e + 4);
  dir.writeUInt16LE(32, e + 6);
  dir.writeUInt32LE(img.png.length, e + 8);
  dir.writeUInt32LE(offset, e + 12);
  offset += img.png.length;
});
writeFileSync(join(outDir, "icon.ico"), Buffer.concat([header, dir, ...images.map((i) => i.png)]));

console.log(`icons written to ${outDir}`);
