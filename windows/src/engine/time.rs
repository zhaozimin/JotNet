//! [INPUT]: 无外部依赖
//! [OUTPUT]: 对外提供 LocalTime(年月日时分秒) 与 weekday()
//! [POS]: engine 的时间基元。win 层用 GetLocalTime 构造它, 测试直接 new 一个, 故 engine 不碰系统时钟
//! [PROTOCOL]: 变更时更新此头部，然后检查 CLAUDE.md

// ============================================================================
//  time - 本地时刻
//
//  v8 直接用 JS Date。这里把"现在几点"变成调用方注入的值: 引擎永远是纯函数,
//  同一输入同一输出, 测试不必伪造时钟。星期由日期算出, 不单独存储, 不会自相矛盾。
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalTime {
    pub year: i32,
    /// 1..=12
    pub month: u32,
    /// 1..=31
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

impl LocalTime {
    pub fn new(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> Self {
        Self { year, month, day, hour, minute, second }
    }

    /// 星期几: 0 = 星期日 … 6 = 星期六 (Sakamoto 算法, 与 JS Date.getDay 一致)
    pub fn weekday(&self) -> usize {
        const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let m = self.month.clamp(1, 12) as usize;
        let y = if m < 3 { self.year - 1 } else { self.year };
        let d = self.day as i32;
        (y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + T[m - 1] + d).rem_euclid(7) as usize
    }
}
