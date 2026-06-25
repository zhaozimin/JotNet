// ============================================================================
//  gen-icon.js - 由品牌母版加工应用图标 build/icon.png (electron-builder 派生 icns/ico)
//
//  母版 build/logo-master.png 是「兜网捉星」3D 写实渲染原画(去 Gemini 水印)。本脚本据固定配方
//  把它图标化: 裁切方形(网兜+金星 hero 居中放大) -> 双线性缩放 -> n=5 超椭圆全出血蒙版
//  -> 2x SSAA box 降采样 -> PNG。纯像素零依赖, 延续"构建产物而非提交 blob"哲学(母版除外)。
//  用法: node scripts/gen-icon.js [size] [out.png]
// ============================================================================
'use strict';
const zlib = require('zlib');
const fs = require('fs');
const path = require('path');

// ---- 图标配方 (母版像素坐标系, 2048²) -------------------------------------
//  网兜+金星 hero 中心约(1049,789); side=1700 居中放大, 网囊/手柄自然出血于方框外(顶部少量留黑)
const MASTER = path.join(__dirname, '..', 'build', 'logo-master.png');
const RECIPE = { side: 1700, cx: 1049, cy: 789, M: 0, n: 5 }; // M=0 全出血, n=5 squircle

// ---- PNG 解码 (8bit, colorType 2/6, filter 0-4, 非隔行) --------------------
function decodePNG(buf) {
  if (buf.readUInt32BE(0) !== 0x89504e47) throw new Error('not png');
  let off = 8, W = 0, H = 0, ct = 0, bd = 0; const idat = [];
  while (off < buf.length) {
    const len = buf.readUInt32BE(off), type = buf.toString('ascii', off + 4, off + 8);
    const data = buf.subarray(off + 8, off + 8 + len);
    if (type === 'IHDR') { W = data.readUInt32BE(0); H = data.readUInt32BE(4); bd = data[8]; ct = data[9]; }
    else if (type === 'IDAT') idat.push(data);
    else if (type === 'IEND') break;
    off += 12 + len;
  }
  if (bd !== 8 || (ct !== 2 && ct !== 6)) throw new Error(`unsupported png bd=${bd} ct=${ct}`);
  const bpp = ct === 6 ? 4 : 3, stride = W * bpp;
  const raw = zlib.inflateSync(Buffer.concat(idat));
  const out = Buffer.alloc(W * H * 4), prev = Buffer.alloc(stride), cur = Buffer.alloc(stride);
  let p = 0;
  for (let y = 0; y < H; y++) {
    const f = raw[p++]; raw.copy(cur, 0, p, p + stride); p += stride;
    for (let i = 0; i < stride; i++) {
      const a = i >= bpp ? cur[i - bpp] : 0, b = prev[i], c = i >= bpp ? prev[i - bpp] : 0;
      let v = cur[i];
      if (f === 1) v += a; else if (f === 2) v += b; else if (f === 3) v += (a + b) >> 1;
      else if (f === 4) { const pp = a + b - c, pa = Math.abs(pp - a), pb = Math.abs(pp - b), pc = Math.abs(pp - c); v += pa <= pb && pa <= pc ? a : pb <= pc ? b : c; }
      cur[i] = v & 255;
    }
    cur.copy(prev, 0, 0, stride);
    for (let x = 0; x < W; x++) {
      const si = x * bpp, di = (y * W + x) * 4;
      out[di] = cur[si]; out[di + 1] = cur[si + 1]; out[di + 2] = cur[si + 2]; out[di + 3] = ct === 6 ? cur[si + 3] : 255;
    }
  }
  return { W, H, rgba: out };
}

// ---- 源图双线性取样 (越界 clamp) -------------------------------------------
function sample(img, fx, fy, dst, di) {
  const { W, H, rgba } = img;
  fx = Math.min(W - 1, Math.max(0, fx)); fy = Math.min(H - 1, Math.max(0, fy));
  const x0 = Math.floor(fx), y0 = Math.floor(fy), x1 = Math.min(W - 1, x0 + 1), y1 = Math.min(H - 1, y0 + 1), rx = fx - x0, ry = fy - y0;
  for (let c = 0; c < 3; c++) {
    const a = rgba[(y0 * W + x0) * 4 + c], b = rgba[(y0 * W + x1) * 4 + c], cc = rgba[(y1 * W + x0) * 4 + c], d = rgba[(y1 * W + x1) * 4 + c];
    dst[di + c] = (a * (1 - rx) + b * rx) * (1 - ry) + (cc * (1 - rx) + d * rx) * ry;
  }
}

// ---- box 2x 降采样 (squircle 边缘与艺术内容同时抗锯齿) ----------------------
function box2(src, T, out) {
  const dst = Buffer.alloc(out * out * 4);
  for (let y = 0; y < out; y++) for (let x = 0; x < out; x++) {
    const di = (y * out + x) * 4;
    for (let c = 0; c < 4; c++) { const s = (2 * y * T + 2 * x) * 4 + c; dst[di + c] = (src[s] + src[s + 4] + src[s + T * 4] + src[s + T * 4 + 4]) >> 2; }
  }
  return dst;
}

// ---- 合成: 裁切方形(cx,cy,side) -> 缩放 -> 超椭圆蒙版(边距 M, 幂 n), 2x SSAA --
function render(size) {
  const img = decodePNG(fs.readFileSync(MASTER));
  const { side, cx, cy, M, n } = RECIPE;
  const T = size * 2, big = Buffer.alloc(T * T * 4);
  for (let Y = 0; Y < T; Y++) for (let X = 0; X < T; X++) {
    const u = (X + 0.5) / T, v = (Y + 0.5) / T, di = (Y * T + X) * 4;
    const sx = (clamp01((u - M) / (1 - 2 * M)) - 0.5) * 2, sy = (clamp01((v - M) / (1 - 2 * M)) - 0.5) * 2;
    if (u < M || u > 1 - M || v < M || v > 1 - M || Math.pow(Math.abs(sx), n) + Math.pow(Math.abs(sy), n) > 1) { big[di + 3] = 0; continue; }
    const ax = (u - M) / (1 - 2 * M), ay = (v - M) / (1 - 2 * M);
    sample(img, cx - side / 2 + ax * side, cy - side / 2 + ay * side, big, di);
    big[di + 3] = 255;
  }
  return encodePNG(box2(big, T, size), size, size);
}
function clamp01(t) { return Math.max(0, Math.min(1, t)); }

// ---- 极简 PNG 编码 (RGBA) --------------------------------------------------
const CRC = (() => { const t = new Uint32Array(256); for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; t[n] = c >>> 0; } return t; })();
function crc32(b) { let c = 0xffffffff; for (let i = 0; i < b.length; i++) c = CRC[(c ^ b[i]) & 0xff] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; }
function chunk(ty, d) {
  const l = Buffer.alloc(4); l.writeUInt32BE(d.length, 0);
  const td = Buffer.concat([Buffer.from(ty, 'ascii'), d]);
  const cr = Buffer.alloc(4); cr.writeUInt32BE(crc32(td), 0);
  return Buffer.concat([l, td, cr]);
}
function encodePNG(rgba, w, h) {
  const sig = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
  const ih = Buffer.alloc(13); ih.writeUInt32BE(w, 0); ih.writeUInt32BE(h, 4); ih[8] = 8; ih[9] = 6;
  const raw = Buffer.alloc((w * 4 + 1) * h);
  for (let y = 0; y < h; y++) { raw[y * (w * 4 + 1)] = 0; rgba.copy(raw, y * (w * 4 + 1) + 1, y * w * 4, (y + 1) * w * 4); }
  return Buffer.concat([sig, chunk('IHDR', ih), chunk('IDAT', zlib.deflateSync(raw, { level: 9 })), chunk('IEND', Buffer.alloc(0))]);
}

// ---- 入口 -----------------------------------------------------------------
const size = Number(process.argv[2]) || 1024;
const out = process.argv[3] || path.join(__dirname, '..', 'build', 'icon.png');
fs.mkdirSync(path.dirname(out), { recursive: true });
fs.writeFileSync(out, render(size));
console.log(`[gen-icon] ${size}² <- logo-master -> ${path.relative(path.join(__dirname, '..'), out)}`);
