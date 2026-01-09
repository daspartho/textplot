//! # textplot
//!
//! minimal, beautiful text plots for terminals.
//!
//! ## philosophy
//!
//! - **primitives, not frameworks** — simple functions that return strings
//! - **composable** — combine with your own formatting, or use raw constants
//! - **no dependencies** — just rust stdlib
//!
//! ## quick start
//!
//! ```rust
//! use textplot::*;
//!
//! // bar chart
//! println!("{}", bar(&[("alpha", 42.0), ("beta", 27.0)], None));
//!
//! // scatter plot
//! println!("{}", scatter(&[("a", 1.0, 10.0), ("b", 5.0, 6.0)], None, None));
//!
//! // atomic gauge for custom layouts
//! println!("progress: {} 75%", gauge(75.0, 100.0, 20));
//! ```
//!
//! ## composition
//!
//! use the constants directly for custom visualizations:
//!
//! ```rust
//! use textplot::{BLOCK, SHADE, SPARK, gauge};
//!
//! // custom dual-metric row
//! let ask = gauge(45.0, 100.0, 10);
//! let asked = gauge(12.0, 100.0, 10);  
//! println!("model  ASK:{}  ASKED:{}", ask, asked);
//!
//! // manual shading
//! let intensity = 0.7;
//! let idx = (intensity * 3.0) as usize;
//! print!("{}", SHADE[idx]);
//! ```

/// fractional blocks for smooth bars: ' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉', '█'
pub const BLOCK: [char; 9] = [' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉', '█'];

/// shading for layers/intensity: '░', '▒', '▓', '█'
pub const SHADE: [char; 4] = ['░', '▒', '▓', '█'];

/// spark chars for inline trends: '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'
pub const SPARK: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

const BRAILLE: u32 = 0x2800;
const BDOT: [[u32; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];

/// atomic bar — the building block.
///
/// ```
/// use textplot::gauge;
/// assert_eq!(gauge(50.0, 100.0, 10), "█████░░░░░");
/// ```
pub fn gauge(val: f64, max: f64, width: usize) -> String {
    if max <= 0.0 || width == 0 { return String::new(); }
    let frac = (val / max).clamp(0.0, 1.0) * width as f64;
    let full = frac as usize;
    let part = ((frac.fract()) * 8.0) as usize;
    let mut s: String = (0..full).map(|_| '█').collect();
    if part > 0 && full < width { s.push(BLOCK[part]); }
    s.extend((0..width.saturating_sub(s.chars().count())).map(|_| '░'));
    s
}

/// compare two values with delta arrow.
///
/// ```
/// use textplot::cmp;
/// println!("{}", cmp(40.0, 100.0, Some(("before", "after"))));
/// // before: 40  after: 100  ▲ 60
/// ```
pub fn cmp(a: f64, b: f64, labels: Option<(&str, &str)>) -> String {
    let (la, lb) = labels.unwrap_or(("A", "B"));
    let delta = b - a;
    let arrow = if delta > 0.0 { "▲" } else if delta < 0.0 { "▼" } else { "=" };
    format!("{}: {:.0}  {}: {:.0}  {} {:.0}", la, a, lb, b, arrow, delta.abs())
}

/// horizontal bar chart.
///
/// ```text
///     alpha  ████████████████████  42.0
///      beta  ████████████▊         27.0
/// ```
pub fn bar<S: AsRef<str>>(data: &[(S, f64)], width: Option<usize>) -> String {
    if data.is_empty() { return String::new(); }
    let bw = width.unwrap_or(20);
    let max = data.iter().map(|(_, v)| *v).fold(f64::MIN, f64::max);
    let lw = data.iter().map(|(l, _)| l.as_ref().chars().count()).max().unwrap_or(0);
    data.iter().map(|(label, val)| {
        let frac = if max > 0.0 { val / max * bw as f64 } else { 0.0 };
        let full = frac as usize;
        let part = ((frac.fract()) * 8.0) as usize;
        let bar: String = (0..full).map(|_| '█')
            .chain(if part > 0 { Some(BLOCK[part]) } else { None })
            .collect();
        format!("{:>lw$}  {:<bw$} {:>8.1}", label.as_ref(), bar, val, bw = bw + 1)
    }).collect::<Vec<_>>().join("\n")
}

/// ranked list with delta from baseline.
///
/// ```text
///  1.  intellect-3  ████████████████  1018 ▲  18
///  2.   qwen3-235b  ██████████████    1011 ▲  11
/// ```
pub fn rank<S: AsRef<str>>(data: &[(S, f64)], baseline: f64, width: Option<usize>) -> String {
    if data.is_empty() { return String::new(); }
    let bw = width.unwrap_or(16);
    let max = data.iter().map(|(_, v)| *v).fold(f64::MIN, f64::max);
    let min = data.iter().map(|(_, v)| *v).fold(f64::MAX, f64::min);
    let range = if (max - min).abs() < f64::EPSILON { 1.0 } else { max - min };
    let lw = data.iter().map(|(l, _)| l.as_ref().chars().count()).max().unwrap_or(0);
    data.iter().enumerate().map(|(i, (label, val))| {
        let bar_len = ((val - min) / range * bw as f64) as usize;
        let bar: String = (0..bar_len).map(|_| '█').collect();
        let delta = val - baseline;
        let arrow = if delta > 0.5 { "▲" } else if delta < -0.5 { "▼" } else { " " };
        format!("{:>2}. {:>lw$}  {:<bw$} {:>7.0} {}{:>4.0}",
                i + 1, label.as_ref(), bar, val, arrow, delta.abs())
    }).collect::<Vec<_>>().join("\n")
}

/// diverging bar — negative left, positive right.
///
/// ```text
///  qwen3-235b                      │████████████████████ +130
///    qwen3-max                   ██│                     -17
/// ```
pub fn diverge<S: AsRef<str>>(data: &[(S, f64)], width: Option<usize>) -> String {
    if data.is_empty() { return String::new(); }
    let bw = width.unwrap_or(20);
    let max_abs = data.iter().map(|(_, v)| v.abs()).fold(0.0_f64, f64::max);
    let lw = data.iter().map(|(l, _)| l.as_ref().chars().count()).max().unwrap_or(0);
    data.iter().map(|(label, val)| {
        let len = if max_abs > 0.0 { (val.abs() / max_abs * bw as f64).round() as usize } else { 0 };
        let bar = "█".repeat(len);
        let (left, right) = if *val >= 0.0 {
            (format!("{:>bw$}", ""), format!("{:<bw$}", bar))
        } else {
            (format!("{:>bw$}", bar), format!("{:<bw$}", ""))
        };
        format!("{:>lw$}  {}│{} {:+.0}", label.as_ref(), left, right, val)
    }).collect::<Vec<_>>().join("\n")
}

/// butterfly chart — two values per row, facing each other.
///
/// ```text
///                 crew           │           impostor
///   qwen3-235b      40       ████│██████████ 100
/// ```
pub fn dual<S: AsRef<str>>(data: &[(S, f64, f64)], labels: Option<(&str, &str)>, width: Option<usize>) -> String {
    if data.is_empty() { return String::new(); }
    let bw = width.unwrap_or(10);
    let (left_label, right_label) = labels.unwrap_or(("A", "B"));
    let max = data.iter().flat_map(|(_, a, b)| [*a, *b]).fold(f64::MIN, f64::max);
    let lw = data.iter().map(|(l, _, _)| l.as_ref().chars().count()).max().unwrap_or(0);
    let mut out = vec![format!("{:>lw$}  {:>6} {:>bw$}│{:<bw$} {:<6}",
                               "", left_label, "", "", right_label)];
    for (label, left, right) in data {
        let l_len = if max > 0.0 { (left / max * bw as f64) as usize } else { 0 };
        let r_len = if max > 0.0 { (right / max * bw as f64) as usize } else { 0 };
        let l_bar = format!("{:>bw$}", "█".repeat(l_len));
        let r_bar = "█".repeat(r_len);
        out.push(format!("{:>lw$}  {:>6.0} {}│{:<bw$} {:<6.0}",
                         label.as_ref(), left, l_bar, r_bar, right));
    }
    out.join("\n")
}

/// stacked bar — composition breakdown.
///
/// ```text
///   qwen3-235b  ███████████████▒▒▒▒▒▒▒▒▒▒▒  100
///                █ survived  ▓ killed  ▒ voted
/// ```
pub fn stack<S: AsRef<str>>(data: &[(S, &[f64])], legend: Option<&[&str]>, width: Option<usize>) -> String {
    if data.is_empty() { return String::new(); }
    let bw = width.unwrap_or(30);
    let max_total: f64 = data.iter().map(|(_, v)| v.iter().sum::<f64>()).fold(0.0, f64::max);
    let lw = data.iter().map(|(l, _)| l.as_ref().chars().count()).max().unwrap_or(0);
    let mut out: Vec<String> = data.iter().map(|(label, vals)| {
        let bar: String = vals.iter().enumerate().map(|(i, &v)| {
            let len = if max_total > 0.0 { (v / max_total * bw as f64) as usize } else { 0 };
            std::iter::repeat_n(SHADE[3 - (i % 4)], len).collect::<String>()
        }).collect();
        let total: f64 = vals.iter().sum();
        format!("{:>lw$}  {:<bw$} {:>6.0}", label.as_ref(), bar, total)
    }).collect();
    if let Some(leg) = legend {
        let leg_str: String = leg.iter().enumerate()
            .map(|(i, &l)| format!("{} {}", SHADE[3 - (i % 4)], l))
            .collect::<Vec<_>>().join("  ");
        out.push(format!("{:>lw$}  {}", "", leg_str));
    }
    out.join("\n")
}

/// dot plot — values on a scale.
///
/// ```text
///   mistral  ·······················●····  42.0
///     alpha  ···········●················  22.0
/// ```
pub fn dot<S: AsRef<str>>(data: &[(S, f64)], range: Option<(f64, f64)>, width: Option<usize>) -> String {
    if data.is_empty() { return String::new(); }
    let w = width.unwrap_or(28);
    let (lo, hi) = range.unwrap_or_else(|| {
        let min = data.iter().map(|(_, v)| *v).fold(f64::MAX, f64::min);
        let max = data.iter().map(|(_, v)| *v).fold(f64::MIN, f64::max);
        (min, max)
    });
    let r = if (hi - lo).abs() < f64::EPSILON { 1.0 } else { hi - lo };
    let lw = data.iter().map(|(l, _)| l.as_ref().chars().count()).max().unwrap_or(0);
    let mut out = Vec::new();
    for (label, val) in data {
        let pos = ((val - lo) / r * (w - 1) as f64).round() as usize;
        let mut line: Vec<char> = (0..w).map(|_| '·').collect();
        line[pos.min(w - 1)] = '●';
        out.push(format!("{:>lw$}  {} {:>7.1}", label.as_ref(), line.iter().collect::<String>(), val));
    }
    out.push(format!("{:>lw$}  {:<w$}", "", format!("{:.0}{}  {:.0}", lo, " ".repeat(w - 8), hi)));
    out.join("\n")
}

/// box plot — distribution quartiles.
///
/// ```text
///     945  ○───────├███████████████│██████┤───○  1018
///          q1=962  median=995  q3=1010
/// ```
pub fn dist(data: &[f64], width: Option<usize>) -> String {
    if data.is_empty() { return String::new(); }
    let w = width.unwrap_or(36);
    let mut s: Vec<f64> = data.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = s.len();
    let (min, max) = (s[0], s[n - 1]);
    let (q1, med, q3) = (s[n / 4], s[n / 2], s[3 * n / 4]);
    let range = if (max - min).abs() < f64::EPSILON { 1.0 } else { max - min };
    let pos = |v: f64| ((v - min) / range * (w - 1) as f64).round() as usize;
    let mut line: Vec<char> = (0..w).map(|_| '─').collect();
    for i in pos(q1)..=pos(q3) { line[i.min(w-1)] = '█'; }
    line[pos(q1).min(w-1)] = '├';
    line[pos(q3).min(w-1)] = '┤';
    line[pos(med).min(w-1)] = '│';
    line[0] = '○';
    line[w - 1] = '○';
    format!("{:>7.0}  {}  {:.0}\n         q1={:.0}  median={:.0}  q3={:.0}",
            min, line.iter().collect::<String>(), max, q1, med, q3)
}

/// sparkline — inline trend.
///
/// ```
/// use textplot::spark;
/// println!("trend: {} 1010", spark(&[980.0, 990.0, 1000.0, 1010.0]));
/// // trend: ▁▃▅█ 1010
/// ```
pub fn spark(data: &[f64]) -> String {
    if data.is_empty() { return String::new(); }
    let min = data.iter().cloned().fold(f64::MAX, f64::min);
    let max = data.iter().cloned().fold(f64::MIN, f64::max);
    let r = if (max - min).abs() < f64::EPSILON { 1.0 } else { max - min };
    data.iter().map(|&v| SPARK[(((v - min) / r * 7.0) as usize).min(7)]).collect()
}

/// win/loss sequence.
///
/// ```text
///   qwen3-235b  ■■□■□■■  5/7  71.4%
/// ```
pub fn seq<S: AsRef<str>>(data: &[(S, &[bool])]) -> String {
    if data.is_empty() { return String::new(); }
    let lw = data.iter().map(|(l, _)| l.as_ref().chars().count()).max().unwrap_or(0);
    data.iter().map(|(label, results)| {
        let s: String = results.iter().map(|&w| if w { '■' } else { '□' }).collect();
        let wins = results.iter().filter(|&&w| w).count();
        let pct = if results.is_empty() { 0.0 } else { wins as f64 / results.len() as f64 * 100.0 };
        format!("{:>lw$}  {}  {:>2}/{}  {:>5.1}%", label.as_ref(), s, wins, results.len(), pct)
    }).collect::<Vec<_>>().join("\n")
}

/// braille line plot — 8x resolution.
///
/// uses unicode braille for smooth curves.
pub fn plot(data: &[f64], size: Option<(usize, usize)>) -> String {
    if data.is_empty() { return String::new(); }
    let (cw, ch) = size.unwrap_or((36, 6));
    let min = data.iter().cloned().fold(f64::MAX, f64::min);
    let max = data.iter().cloned().fold(f64::MIN, f64::max);
    let range = if (max - min).abs() < f64::EPSILON { 1.0 } else { max - min };
    let (dw, dh) = (cw * 2, ch * 4);
    let mut dots = vec![vec![false; dw]; dh];
    for i in 0..data.len() {
        let x = if data.len() > 1 { i * (dw - 1) / (data.len() - 1) } else { dw / 2 };
        let y = dh - 1 - (((data[i] - min) / range * (dh - 1) as f64).round() as usize).min(dh - 1);
        dots[y][x] = true;
        if i + 1 < data.len() {
            let x2 = (i + 1) * (dw - 1) / (data.len() - 1);
            let y2 = dh - 1 - (((data[i + 1] - min) / range * (dh - 1) as f64).round() as usize).min(dh - 1);
            let steps = (x2 as isize - x as isize).abs().max((y2 as isize - y as isize).abs()) as usize;
            for s in 0..=steps {
                let t = if steps > 0 { s as f64 / steps as f64 } else { 0.0 };
                let px = (x as f64 + t * (x2 as f64 - x as f64)).round() as usize;
                let py = (y as f64 + t * (y2 as f64 - y as f64)).round() as usize;
                if px < dw && py < dh { dots[py][px] = true; }
            }
        }
    }
    let mut out = Vec::new();
    for cy in 0..ch {
        let row: String = (0..cw).map(|cx| {
            let mut code = BRAILLE;
            for dy in 0..4 { for dx in 0..2 {
                if dots[cy * 4 + dy][cx * 2 + dx] { code += BDOT[dy][dx]; }
            }}
            char::from_u32(code).unwrap_or(' ')
        }).collect();
        let lbl = if cy == 0 { format!("{:>6.0}", max) }
                  else if cy == ch - 1 { format!("{:>6.0}", min) }
                  else { "      ".into() };
        out.push(format!("{} │{}", lbl, row));
    }
    out.join("\n")
}

/// 2d scatter — points with labels.
///
/// ```text
///    991 │                    ●                    gpt-5.2
///        │●                      ●                 deepseek, grok-4
///    935 │ ●                                       llama-4
///        └────────────────────────────────────────
///         1                                30
/// ```
pub fn scatter<S: AsRef<str>>(data: &[(S, f64, f64)], axes: Option<(&str, &str)>, size: Option<(usize, usize)>) -> String {
    if data.is_empty() { return String::new(); }
    let (w, h) = size.unwrap_or((40, 12));
    let x_min = data.iter().map(|(_, x, _)| *x).fold(f64::MAX, f64::min);
    let x_max = data.iter().map(|(_, x, _)| *x).fold(f64::MIN, f64::max);
    let y_min = data.iter().map(|(_, _, y)| *y).fold(f64::MAX, f64::min);
    let y_max = data.iter().map(|(_, _, y)| *y).fold(f64::MIN, f64::max);
    let x_r = if (x_max - x_min).abs() < f64::EPSILON { 1.0 } else { x_max - x_min };
    let y_r = if (y_max - y_min).abs() < f64::EPSILON { 1.0 } else { y_max - y_min };
    let mut grid: Vec<Vec<char>> = vec![vec![' '; w]; h];
    let mut row_labels: Vec<Vec<&str>> = vec![Vec::new(); h];
    for (label, x, y) in data {
        let px = ((x - x_min) / x_r * (w - 1) as f64).round() as usize;
        let py = h - 1 - ((y - y_min) / y_r * (h - 1) as f64).round() as usize;
        let (px, py) = (px.min(w - 1), py.min(h - 1));
        grid[py][px] = '●';
        row_labels[py].push(label.as_ref());
    }
    let (xl, yl) = axes.unwrap_or(("", ""));
    let mut out = Vec::new();
    if !yl.is_empty() { out.push(format!("{:>6}", yl)); }
    for (i, row) in grid.iter().enumerate() {
        let yv = if i == 0 { format!("{:>6.0}", y_max) }
                 else if i == h - 1 { format!("{:>6.0}", y_min) }
                 else { "      ".into() };
        let labels = if row_labels[i].is_empty() { String::new() }
                     else { format!(" {}", row_labels[i].join(", ")) };
        out.push(format!("{} │{}{}", yv, row.iter().collect::<String>(), labels));
    }
    out.push(format!("       └{}", "─".repeat(w)));
    out.push(format!("        {:.0}{}{:.0}", x_min, " ".repeat(w - 8), x_max));
    if !xl.is_empty() { out.push(format!("        {:^w$}", xl)); }
    out.join("\n")
}

/// parallel bars — multiple metrics per row.
///
/// ```text
///              win%     surv%    acc%
///   gpt-5.2  ████░░  43%  █░░░  14%  ██░░  22%
/// ```
pub fn multi<S: AsRef<str>>(data: &[(S, &[f64])], headers: Option<&[&str]>, width: Option<usize>) -> String {
    if data.is_empty() { return String::new(); }
    let bw = width.unwrap_or(8);
    let max: f64 = data.iter().flat_map(|(_, v)| v.iter().copied()).fold(f64::MIN, f64::max);
    let lw = data.iter().map(|(l, _)| l.as_ref().chars().count()).max().unwrap_or(0);
    let mut out = Vec::new();
    if let Some(h) = headers {
        out.push(format!("{:>lw$}  {}", "", h.iter().map(|s| format!("{:^width$}", s, width = bw + 6)).collect::<String>()));
    }
    for (label, vals) in data {
        let bars: String = vals.iter().map(|&v| {
            let len = if max > 0.0 { (v / max * bw as f64) as usize } else { 0 };
            format!("{}{} {:>3.0}%", "█".repeat(len), "░".repeat(bw - len), v)
        }).collect::<Vec<_>>().join("  ");
        out.push(format!("{:>lw$}  {}", label.as_ref(), bars));
    }
    out.join("\n")
}

/// heatmap — 2d intensity grid.
///
/// uses shading: ░▒▓█
pub fn heat<S: AsRef<str>>(data: &[Vec<f64>], rows: Option<&[S]>, cols: Option<&[S]>) -> String {
    if data.is_empty() { return String::new(); }
    let min = data.iter().flatten().cloned().fold(f64::MAX, f64::min);
    let max = data.iter().flatten().cloned().fold(f64::MIN, f64::max);
    let r = if (max - min).abs() < f64::EPSILON { 1.0 } else { max - min };
    let lw = rows.map(|l| l.iter().map(|s| s.as_ref().chars().count()).max().unwrap_or(0)).unwrap_or(0);
    let mut out = Vec::new();
    if let Some(c) = cols {
        out.push(format!("{:>lw$}  {}", "", c.iter().map(|s| {
            let t = s.as_ref(); if t.len() > 2 { t[..2].to_string() } else { t.to_string() }
        }).collect::<Vec<_>>().join("")));
    }
    for (i, row) in data.iter().enumerate() {
        let cells: String = row.iter().map(|&v| {
            let idx = ((v - min) / r * 3.0).round() as usize;
            format!("{0}{0}", SHADE[idx.min(3)])
        }).collect();
        let label = rows.and_then(|l| l.get(i)).map(|s| s.as_ref()).unwrap_or("");
        out.push(format!("{:>lw$}  {}", label, cells));
    }
    out.join("\n")
}

/// table — aligned columns.
///
/// ```text
///     model   elo  win%
/// ─────────────────────
///   gpt-5.2   991    50
/// ```
pub fn table<S: AsRef<str>>(headers: &[S], rows: &[Vec<S>]) -> String {
    if headers.is_empty() { return String::new(); }
    let mut w: Vec<_> = headers.iter().map(|h| h.as_ref().chars().count()).collect();
    for row in rows {
        for (i, c) in row.iter().enumerate() {
            if i < w.len() { w[i] = w[i].max(c.as_ref().chars().count()); }
        }
    }
    let h: String = headers.iter().enumerate()
        .map(|(i, h)| format!("{:>w$}", h.as_ref(), w = w[i]))
        .collect::<Vec<_>>().join("  ");
    let sep: String = w.iter().map(|&n| "─".repeat(n)).collect::<Vec<_>>().join("──");
    let rs: Vec<String> = rows.iter().map(|row| {
        row.iter().enumerate()
            .map(|(i, c)| format!("{:>w$}", c.as_ref(), w = w.get(i).copied().unwrap_or(0)))
            .collect::<Vec<_>>().join("  ")
    }).collect();
    std::iter::once(h).chain(std::iter::once(sep)).chain(rs).collect::<Vec<_>>().join("\n")
}

/// profile card — entity at a glance.
///
/// ```text
/// ╭─ claude-opus-4.5 ──────────────────
/// │      elo  ··········●·····    995
/// │ win rate  ······●·········     43
/// ╰────────────────────────────────────
/// ```
pub fn profile<S: AsRef<str>>(name: &str, metrics: &[(S, f64, f64, f64)], width: Option<usize>) -> String {
    if metrics.is_empty() { return String::new(); }
    let bw = width.unwrap_or(16);
    let lw = metrics.iter().map(|(l, _, _, _)| l.as_ref().chars().count()).max().unwrap_or(0);
    let total_w = lw + bw + 12;
    let mut out = vec![format!("╭─ {} {}", name, "─".repeat(total_w.saturating_sub(name.chars().count() + 3)))];
    for (label, val, lo, hi) in metrics {
        let range = if (hi - lo).abs() < f64::EPSILON { 1.0 } else { hi - lo };
        let pos = ((val - lo) / range * (bw - 1) as f64).round() as usize;
        let mut line: Vec<char> = (0..bw).map(|_| '·').collect();
        line[pos.min(bw - 1)] = '●';
        out.push(format!("│ {:>lw$}  {} {:>6.0}", label.as_ref(), line.iter().collect::<String>(), val));
    }
    out.push(format!("╰{}", "─".repeat(total_w)));
    out.join("\n")
}
