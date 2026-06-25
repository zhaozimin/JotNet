/**
 * [INPUT]: 依赖 electron 的 nativeImage / NativeImage, ../shared/types 的 TrayIconSpec/TrayPreset
 * [OUTPUT]: 对外提供 trayVisual(spec) — 解析出菜单栏图标 { image, title }
 * [POS]: main 的图标基元, 代码绘制四款预设(星/头像/宝石/记事本, 默认实心黄星 — 呼应 app logo 捉到的金星)避免二进制依赖; 另支持任意字符与自有图片(对所有人开放)
 * [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md
 */

import { nativeImage, NativeImage } from 'electron';
import { TrayIconSpec, TrayPreset } from '../shared/types';

// ============================================================================
//  icon - 程序化绘制 + 自定义状态栏图标
//
//  内置预设皆带符号距离场(SDF)填充/描边并集, 纯位图生成、仓库零二进制。默认"星"为实心金黄
//  五角星, 经 color 上色作非模板图(菜单栏恒亮该色); 其余三款(头像/宝石/记事本)无 color, 作单色
//  模板图自适应深浅。另两态: 任意字符走 Tray.setTitle, 自有图片走 nativeImage.createFromDataURL。
//  非法/缺失一律回落默认星。
// ============================================================================

/** 菜单栏视觉: title 非空时以文字呈现(此时 image 透明占位) */
export interface TrayVisual {
  image: NativeImage;
  title: string;
}

export function trayVisual(spec: TrayIconSpec): TrayVisual {
  if (!spec) return { image: presetImage('star'), title: '' };
  if (spec.kind === 'glyph' && spec.char.trim()) return { image: nativeImage.createEmpty(), title: spec.char.trim() };
  if (spec.kind === 'image') {
    const img = nativeImage.createFromDataURL(spec.dataUrl);
    if (!img.isEmpty()) return { image: img.resize({ height: 22, quality: 'best' }), title: '' };
  }
  if (spec.kind === 'preset') return { image: presetImage(spec.preset), title: '' };
  return { image: presetImage('star'), title: '' };
}

// ---- 预设: 22 / 44(@2x) 双尺寸模板图 ---------------------------------------

function presetImage(preset: TrayPreset): NativeImage {
  const p = PRESET[preset] ?? PRESET.star;
  const img = nativeImage.createFromBitmap(renderShape(22, p), { width: 22, height: 22 });
  img.addRepresentation({ scaleFactor: 2, width: 44, height: 44, buffer: renderShape(44, p) });
  if (!p.color) img.setTemplateImage(true); // 仅单色预设作模板自适应深浅; 有色预设(星)恒亮该色
  return img;
}

/** 一款预设 = 形状谓词 + 可选填充色(RGB)。有 color = 彩色非模板; 无 color = 单色模板 */
interface Preset {
  in: (u: number, v: number) => boolean;
  color?: readonly [number, number, number];
}

const STAR_GOLD: readonly [number, number, number] = [255, 192, 0]; // #FFC000 金黄, 深浅菜单栏皆清晰
const PRESET: Record<TrayPreset, Preset> = {
  star: { in: inStar, color: STAR_GOLD },
  avatar: { in: inAvatar },
  gem: { in: inGem },
  notepad: { in: inNotepad },
};

/** 渲染某尺寸: SS 超采样抗锯齿, 写预乘 BGRA(无 color 即纯 alpha 模板, 等价旧 renderMono) */
function renderShape(size: number, p: Preset): Buffer {
  const SS = 4;
  const buf = Buffer.alloc(size * size * 4);
  const [r, g, b] = p.color ?? [0, 0, 0];
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      let hits = 0;
      for (let sy = 0; sy < SS; sy++) {
        for (let sx = 0; sx < SS; sx++) {
          if (p.in((x + (sx + 0.5) / SS) / size, (y + (sy + 0.5) / SS) / size)) hits++;
        }
      }
      const cov = hits / (SS * SS), i = (y * size + x) * 4;
      buf[i] = Math.round(b * cov);       // B (预乘 alpha)
      buf[i + 1] = Math.round(g * cov);   // G
      buf[i + 2] = Math.round(r * cov);   // R
      buf[i + 3] = Math.round(cov * 255); // A
    }
  }
  return buf;
}

// ============================================================================
//  形状谓词 (归一化坐标, y 向下) —— 每个预设一条 inXxx, 调参即调形
// ============================================================================

// ---- 预设·星 (品牌默认): 实心五角星, 经 STAR_GOLD 上色作非模板图 — 呼应 app logo 捉到的金星 ----
const STAR = { R: 0.42, rf: 0.46, round: 0.02 }; // 外半径 / 内外半径比(越小越尖) / 圆角(SDF 外扩)

function inStar(u: number, v: number): boolean {
  const px = u - 0.5, py = 0.5 - v;                          // 翻 y 使星尖朝上
  return sdStar5(px, py, STAR.R, STAR.rf) - STAR.round < 0;  // 实心: 距离场内即前景, 减 round 得圆角
}

// ---- 预设①: 作者头像 (光头 + 圆角方框眼镜 + 平眉 + 点睛) ---------------------
const HEAD = { cx: 0.5, cy: 0.46, rx: 0.32, ry: 0.35, w: 0.02 };
const LENS = { lx: 0.37, rx: 0.63, cy: 0.475, hx: 0.108, hy: 0.078, r: 0.05, w: 0.018 };
const BROW = { y: 0.325, half: 0.072, gap: 0.135, w: 0.015 };
const EYE = { cy: 0.49, r: 0.024 };
const BRIDGE = { y: 0.46, w: 0.018 };

function inAvatar(u: number, v: number): boolean {
  if (Math.abs(sdEllipse(u - HEAD.cx, v - HEAD.cy, HEAD.rx, HEAD.ry)) < HEAD.w) return true;
  if (Math.abs(sdRoundBox(u - LENS.lx, v - LENS.cy, LENS.hx, LENS.hy, LENS.r)) < LENS.w) return true;
  if (Math.abs(sdRoundBox(u - LENS.rx, v - LENS.cy, LENS.hx, LENS.hy, LENS.r)) < LENS.w) return true;
  if (sdSegment(u, v, LENS.lx + LENS.hx, BRIDGE.y, LENS.rx - LENS.hx, BRIDGE.y) < BRIDGE.w) return true;
  if (sdSegment(u, v, 0.5 - BROW.gap - BROW.half, BROW.y, 0.5 - BROW.gap + BROW.half, BROW.y) < BROW.w) return true;
  if (sdSegment(u, v, 0.5 + BROW.gap - BROW.half, BROW.y, 0.5 + BROW.gap + BROW.half, BROW.y) < BROW.w) return true;
  if (sdCircle(u, v, LENS.lx, EYE.cy, EYE.r) < 0) return true;
  if (sdCircle(u, v, LENS.rx, EYE.cy, EYE.r) < 0) return true;
  return false;
}

// ---- 预设②: 几何宝石 (实心多边形 减去 居中加号镂空) ------------------------
const GEM: ReadonlyArray<readonly [number, number]> = [
  [0.32, 0.15], [0.68, 0.15], [0.9, 0.42], [0.5, 0.95], [0.1, 0.42],
];

function inGem(u: number, v: number): boolean {
  return inConvex(u, v, GEM) && !inPlus(u, v);
}

function inPlus(u: number, v: number): boolean {
  const cx = 0.5, cy = 0.47, L = 0.17, T = 0.058;
  const vBar = Math.abs(u - cx) <= T && Math.abs(v - cy) <= L;
  const hBar = Math.abs(v - cy) <= T && Math.abs(u - cx) <= L;
  return vBar || hBar;
}

// ---- 预设③: 记事本 (圆角纸张轮廓 + 顶部装订带 + 横线) ------------------------
function inNotepad(u: number, v: number): boolean {
  const paper = sdRoundBox(u - 0.5, v - 0.5, 0.26, 0.34, 0.06);
  if (Math.abs(paper) < 0.02) return true;            // 纸张轮廓描边
  if (paper < 0 && v > 0.22 && v < 0.29) return true; // 顶部装订带(实心)
  for (const ly of [0.46, 0.59, 0.72]) {              // 三条横线(末行略短)
    const right = ly === 0.72 ? 0.6 : 0.66;
    if (sdSegment(u, v, 0.34, ly, right, ly) < 0.018) return true;
  }
  return false;
}

// ---- SDF / 几何基元: 带符号距离 <0 在内, 描边即 |dist| < 半宽 -----------------

/** 五角星带符号距离(iq), 点朝 +y; rf 为内外半径比(越小越尖) */
function sdStar5(px: number, py: number, r: number, rf: number): number {
  const k1x = 0.809016994375, k1y = -0.587785252292, k2x = -k1x, k2y = k1y;
  px = Math.abs(px);
  let d = Math.max(k1x * px + k1y * py, 0); px -= 2 * d * k1x; py -= 2 * d * k1y;
  d = Math.max(k2x * px + k2y * py, 0); px -= 2 * d * k2x; py -= 2 * d * k2y;
  px = Math.abs(px); py -= r;
  const bax = rf * -k1y, bay = rf * k1x - 1;
  const h = Math.max(0, Math.min(r, (px * bax + py * bay) / (bax * bax + bay * bay)));
  return Math.hypot(px - bax * h, py - bay * h) * Math.sign(py * bax - px * bay);
}

/** 椭圆带符号距离的标准近似(iq) */
function sdEllipse(px: number, py: number, rx: number, ry: number): number {
  const k1 = Math.hypot(px / rx, py / ry);
  if (k1 === 0) return -Math.min(rx, ry);
  const k2 = Math.hypot(px / (rx * rx), py / (ry * ry));
  return (k1 * (k1 - 1)) / k2;
}

/** 圆角矩形带符号距离 */
function sdRoundBox(px: number, py: number, hx: number, hy: number, r: number): number {
  const qx = Math.abs(px) - hx + r;
  const qy = Math.abs(py) - hy + r;
  return Math.hypot(Math.max(qx, 0), Math.max(qy, 0)) + Math.min(Math.max(qx, qy), 0) - r;
}

/** 点到线段的无符号距离 */
function sdSegment(px: number, py: number, ax: number, ay: number, bx: number, by: number): number {
  const pax = px - ax, pay = py - ay;
  const bax = bx - ax, bay = by - ay;
  const h = Math.max(0, Math.min(1, (pax * bax + pay * bay) / (bax * bax + bay * bay)));
  return Math.hypot(pax - bax * h, pay - bay * h);
}

/** 圆带符号距离 */
function sdCircle(px: number, py: number, cx: number, cy: number, r: number): number {
  return Math.hypot(px - cx, py - cy) - r;
}

/** 点在凸多边形内: 所有边叉积同号 */
function inConvex(u: number, v: number, poly: ReadonlyArray<readonly [number, number]>): boolean {
  let sign = 0;
  for (let i = 0; i < poly.length; i++) {
    const [ax, ay] = poly[i];
    const [bx, by] = poly[(i + 1) % poly.length];
    const cross = (bx - ax) * (v - ay) - (by - ay) * (u - ax);
    const s = cross > 0 ? 1 : cross < 0 ? -1 : 0;
    if (s !== 0) {
      if (sign === 0) sign = s;
      else if (s !== sign) return false;
    }
  }
  return true;
}
