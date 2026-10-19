//! [INPUT]: 依赖 ./config 的 TrayPreset
//! [OUTPUT]: 对外提供 render_preset(preset, size, mono_rgb) — 输出 BGRA(非预乘 alpha) 位图; STAR_GOLD
//! [POS]: engine 的托盘图标光栅化, 移植自 v8 main/icon.ts 的 SDF 形状; win/icon 把结果包成 HICON。纯数学, 故放 engine 可测
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

use super::config::TrayPreset;

// ============================================================================
//  shapes - 程序化绘制四款预设, 仓库与 exe 里都没有图标位图
//
//  星(默认)恒为金黄 #FFC000; 头像 / 宝石 / 记事本是单色, 颜色由调用方按任务栏深浅给出
//  (v8 在 Windows 上把单色预设画成黑色, 深色任务栏上看不见)。
//  每像素 4×4 超采样抗锯齿; 形状谓词在归一化坐标 (u, v) ∈ [0,1]² 上判断, y 向下。
// ============================================================================

pub const STAR_GOLD: [u8; 3] = [255, 192, 0];

/// size×size 的 BGRA 位图, 自上而下逐行
pub fn render_preset(preset: TrayPreset, size: u32, mono_rgb: [u8; 3]) -> Vec<u8> {
    let (inside, [r, g, b]): (fn(f64, f64) -> bool, [u8; 3]) = match preset {
        TrayPreset::Star => (in_star, STAR_GOLD),
        TrayPreset::Avatar => (in_avatar, mono_rgb),
        TrayPreset::Gem => (in_gem, mono_rgb),
        TrayPreset::Notepad => (in_notepad, mono_rgb),
    };
    const SS: u32 = 4;
    let n = size as f64;
    let mut buf = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let mut hits = 0;
            for sy in 0..SS {
                for sx in 0..SS {
                    let u = (x as f64 + (sx as f64 + 0.5) / SS as f64) / n;
                    let v = (y as f64 + (sy as f64 + 0.5) / SS as f64) / n;
                    if inside(u, v) {
                        hits += 1;
                    }
                }
            }
            if hits > 0 {
                let i = ((y * size + x) * 4) as usize;
                buf[i] = b;
                buf[i + 1] = g;
                buf[i + 2] = r;
                buf[i + 3] = (hits * 255 / (SS * SS)) as u8;
            }
        }
    }
    buf
}

// ---- 星: 实心五角星, 外半径 / 内外半径比 / 圆角 ----------------------------------
fn in_star(u: f64, v: f64) -> bool {
    sd_star5(u - 0.5, 0.5 - v, 0.42, 0.46) - 0.02 < 0.0
}

// ---- 头像: 光头 + 圆角方框眼镜 + 平眉 + 点睛 --------------------------------------
fn in_avatar(u: f64, v: f64) -> bool {
    let (lx, rx, cy, hx, hy, r, w) = (0.37, 0.63, 0.475, 0.108, 0.078, 0.05, 0.018);
    let (brow_y, half, gap, brow_w) = (0.325, 0.072, 0.135, 0.015);
    sd_ellipse(u - 0.5, v - 0.46, 0.32, 0.35).abs() < 0.02
        || sd_round_box(u - lx, v - cy, hx, hy, r).abs() < w
        || sd_round_box(u - rx, v - cy, hx, hy, r).abs() < w
        || sd_segment(u, v, lx + hx, 0.46, rx - hx, 0.46) < 0.018
        || sd_segment(u, v, 0.5 - gap - half, brow_y, 0.5 - gap + half, brow_y) < brow_w
        || sd_segment(u, v, 0.5 + gap - half, brow_y, 0.5 + gap + half, brow_y) < brow_w
        || sd_circle(u, v, lx, 0.49, 0.024) < 0.0
        || sd_circle(u, v, rx, 0.49, 0.024) < 0.0
}

// ---- 宝石: 实心多边形减去居中加号镂空 ---------------------------------------------
const GEM: [(f64, f64); 5] = [(0.32, 0.15), (0.68, 0.15), (0.9, 0.42), (0.5, 0.95), (0.1, 0.42)];

fn in_gem(u: f64, v: f64) -> bool {
    let (cx, cy, l, t) = (0.5, 0.47, 0.17, 0.058);
    let plus = ((u - cx).abs() <= t && (v - cy).abs() <= l) || ((v - cy).abs() <= t && (u - cx).abs() <= l);
    in_convex(u, v, &GEM) && !plus
}

// ---- 记事本: 圆角纸张轮廓 + 顶部装订带 + 三条横线(末行略短) -----------------------
fn in_notepad(u: f64, v: f64) -> bool {
    let paper = sd_round_box(u - 0.5, v - 0.5, 0.26, 0.34, 0.06);
    paper.abs() < 0.02
        || (paper < 0.0 && v > 0.22 && v < 0.29)
        || [(0.46, 0.66), (0.59, 0.66), (0.72, 0.6)].iter().any(|&(ly, right)| sd_segment(u, v, 0.34, ly, right, ly) < 0.018)
}

// ============================================================================
//  SDF 基元: 带符号距离 < 0 在形内, 描边即 |d| < 半宽
// ============================================================================

/// 五角星(iq), 尖朝 +y; rf 为内外半径比
fn sd_star5(px: f64, py: f64, r: f64, rf: f64) -> f64 {
    let (k1x, k1y) = (0.809016994375, -0.587785252292);
    let (k2x, k2y) = (-k1x, k1y);
    let (mut px, mut py) = (px.abs(), py);
    let d = (k1x * px + k1y * py).max(0.0);
    px -= 2.0 * d * k1x;
    py -= 2.0 * d * k1y;
    let d = (k2x * px + k2y * py).max(0.0);
    px -= 2.0 * d * k2x;
    py -= 2.0 * d * k2y;
    px = px.abs();
    py -= r;
    let (bax, bay) = (rf * -k1y, rf * k1x - 1.0);
    let h = ((px * bax + py * bay) / (bax * bax + bay * bay)).clamp(0.0, r);
    (px - bax * h).hypot(py - bay * h) * js_sign(py * bax - px * bay)
}

fn sd_ellipse(px: f64, py: f64, rx: f64, ry: f64) -> f64 {
    let k1 = (px / rx).hypot(py / ry);
    if k1 == 0.0 {
        return -rx.min(ry);
    }
    let k2 = (px / (rx * rx)).hypot(py / (ry * ry));
    k1 * (k1 - 1.0) / k2
}

fn sd_round_box(px: f64, py: f64, hx: f64, hy: f64, r: f64) -> f64 {
    let qx = px.abs() - hx + r;
    let qy = py.abs() - hy + r;
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
}

fn sd_segment(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let (pax, pay, bax, bay) = (px - ax, py - ay, bx - ax, by - ay);
    let h = ((pax * bax + pay * bay) / (bax * bax + bay * bay)).clamp(0.0, 1.0);
    (pax - bax * h).hypot(pay - bay * h)
}

fn sd_circle(px: f64, py: f64, cx: f64, cy: f64, r: f64) -> f64 {
    (px - cx).hypot(py - cy) - r
}

/// 凸多边形内: 所有边叉积同号
fn in_convex(u: f64, v: f64, poly: &[(f64, f64)]) -> bool {
    let mut sign = 0.0;
    for i in 0..poly.len() {
        let (ax, ay) = poly[i];
        let (bx, by) = poly[(i + 1) % poly.len()];
        let s = js_sign((bx - ax) * (v - ay) - (by - ay) * (u - ax));
        if s != 0.0 {
            if sign == 0.0 {
                sign = s;
            } else if s != sign {
                return false;
            }
        }
    }
    true
}

/// JS 的 Math.sign: 0 返回 0(Rust 的 f64::signum 对 0 返回 1)
fn js_sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        0.0
    }
}
