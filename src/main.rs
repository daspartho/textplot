use clap::{Parser, Subcommand};
use serde::Deserialize;
use std::io::{self, Read};
use textplot::*;

#[derive(Parser)]
#[command(name = "textplot")]
#[command(about = "beautiful text plots for terminals.")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// horizontal bar chart.
    /// input: [["label", value], ...]
    #[command(after_help = r#"example:
  echo '[["alpha", 42], ["beta", 27]]' | textplot bar
      alpha  ████████████████████       42
       beta  ████████████▊              27"#)]
    Bar {
        #[arg(short, long)]
        width: Option<usize>,
        #[arg(short = 'D', long, num_args = 0..=1, default_missing_value = "1")]
        decimals: Option<usize>,
    },

    /// ranked list with delta from baseline.
    /// input: [["label", value], ...]
    #[command(after_help = r#"example:
  echo '[["intellect-3", 1018], ["qwen3-235b", 1011]]' | textplot rank -b 1000
   1.  intellect-3  ████████████████  1018 ▲  18
   2.   qwen3-235b  ██████████████    1011 ▲  11"#)]
    Rank {
        #[arg(short, long, default_value = "0")]
        baseline: f64,
        #[arg(short, long)]
        width: Option<usize>,
        #[arg(short = 'D', long, num_args = 0..=1, default_missing_value = "1")]
        decimals: Option<usize>,
    },

    /// diverging bar — negative left, positive right.
    /// input: [["label", value], ...]
    #[command(after_help = r#"example:
  echo '[["qwen3-235b", 130], ["qwen3-max", -17]]' | textplot diverge
  qwen3-235b                      │████████████████████ +130
    qwen3-max                   ██│                     -17"#)]
    Diverge {
        #[arg(short, long)]
        width: Option<usize>,
        #[arg(short = 'D', long, num_args = 0..=1, default_missing_value = "1")]
        decimals: Option<usize>,
    },

    /// butterfly chart — two values per row, facing each other.
    /// input: [["label", left, right], ...]
    #[command(after_help = r#"example:
  echo '[["qwen3-235b", 40, 100]]' | textplot dual -l "crew,impostor"
                  crew           │           impostor
    qwen3-235b      40       ████│██████████ 100"#)]
    Dual {
        #[arg(short, long)]
        labels: Option<String>,
        #[arg(short, long)]
        width: Option<usize>,
        #[arg(short = 'D', long, num_args = 0..=1, default_missing_value = "1")]
        decimals: Option<usize>,
    },

    /// stacked bar — composition breakdown.
    /// input: [["label", [v1, v2, ...]], ...]
    #[command(after_help = r#"example:
  echo '[["qwen3-235b", [60, 15, 25]]]' | textplot stack -l "survived,killed,voted"
  qwen3-235b  ███████████████▒▒▒▒▒▒▒▒▒▒▒  100
               █ survived  ▓ killed  ▒ voted"#)]
    Stack {
        #[arg(short, long)]
        legend: Option<String>,
        #[arg(short, long)]
        width: Option<usize>,
        #[arg(short = 'D', long, num_args = 0..=1, default_missing_value = "1")]
        decimals: Option<usize>,
    },

    /// dot plot — values on a scale.
    /// input: [["label", value], ...]
    #[command(after_help = r#"example:
  echo '[["mistral", 42], ["alpha", 22]]' | textplot dot
  mistral  ·······················●····      42
    alpha  ···········●················      22
           22                            42"#)]
    Dot {
        #[arg(short, long)]
        range: Option<String>,
        #[arg(short, long)]
        width: Option<usize>,
        #[arg(short = 'D', long, num_args = 0..=1, default_missing_value = "1")]
        decimals: Option<usize>,
    },

    /// box plot — distribution quartiles.
    /// input: [value, value, ...]
    #[command(after_help = r#"example:
  echo '[945, 962, 980, 995, 1000, 1010, 1018]' | textplot dist
    945  ○───────├███████████████│██████┤───○  1018
         q1=962  median=995  q3=1010"#)]
    Dist {
        #[arg(short, long)]
        width: Option<usize>,
        #[arg(short = 'D', long, num_args = 0..=1, default_missing_value = "1")]
        decimals: Option<usize>,
    },

    /// sparkline — inline trend.
    /// input: [value, value, ...]
    #[command(after_help = r#"example:
  echo '[980, 990, 1000, 1010]' | textplot spark
  ▁▃▅█"#)]
    Spark,

    /// win/loss sequence.
    /// input: [["label", [true, false, ...]], ...]
    #[command(after_help = r#"example:
  echo '[["qwen3-235b", [true, true, false, true, false, true, true]]]' | textplot seq
  qwen3-235b  ■■□■□■■  5/7    71%"#)]
    Seq {
        #[arg(short = 'D', long, num_args = 0..=1, default_missing_value = "1")]
        decimals: Option<usize>,
    },

    /// braille line plot — 8x resolution.
    /// input: [value, value, ...]
    #[command(after_help = r#"example:
  echo '[1, 4, 2, 5, 3, 6, 4, 7]' | textplot plot
       7 │⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⠔⠁
         │⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⠤⠊⠀⠀⢀⠔⠁⠈⠢⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⠤⠊⠁⠀⠀⢀⠔⠁⠀⠀
       1 │⣀⣀⠤⠤⠒⠒⠊⠉⠉⠉⠉⠑⠒⠤⢄⣀⠀⠀⠀⠀⠀⠀⢀⡠⠤⠒⠊⠉⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⠢⡀⠀⠀⠀⣀⠤⠤⠒⠊⠉⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀"#)]
    Plot {
        #[arg(short, long)]
        width: Option<usize>,
        #[arg(short = 'H', long)]
        height: Option<usize>,
        #[arg(short = 'D', long, num_args = 0..=1, default_missing_value = "1")]
        decimals: Option<usize>,
    },

    /// 2d scatter — points with labels.
    /// input: [["label", x, y], ...]
    #[command(after_help = r#"example:
  echo '[["gpt-5.2", 30, 991], ["deepseek", 1, 980], ["grok-4", 20, 980], ["llama-4", 2, 935]]' | textplot scatter
   991 │                    ●                    gpt-5.2
       │●                      ●                 deepseek, grok-4
   935 │ ●                                       llama-4
       └────────────────────────────────────────
        1                                30"#)]
    Scatter {
        #[arg(short, long)]
        axes: Option<String>,
        #[arg(short, long)]
        width: Option<usize>,
        #[arg(short = 'H', long)]
        height: Option<usize>,
        #[arg(short = 'D', long, num_args = 0..=1, default_missing_value = "1")]
        decimals: Option<usize>,
    },

    /// parallel bars — multiple metrics per row.
    /// input: [["label", [v1, v2, ...]], ...]
    #[command(after_help = r#"example:
  echo '[["gpt-5.2", [43, 14, 22]]]' | textplot multi --headers "win%,surv%,acc%"
             win%     surv%    acc%
  gpt-5.2  ████░░  43%  █░░░  14%  ██░░  22%"#)]
    Multi {
        #[arg(long)]
        headers: Option<String>,
        #[arg(short, long)]
        width: Option<usize>,
        #[arg(short = 'D', long, num_args = 0..=1, default_missing_value = "1")]
        decimals: Option<usize>,
    },

    /// heatmap — 2d intensity grid.
    /// input: {"data": [[v, ...], ...], "rows": [...], "cols": [...]}
    #[command(after_help = r#"example:
  echo '{"data": [[1,2,3], [4,5,6]], "rows": ["a","b"], "cols": ["x","y","z"]}' | textplot heat
     x  y  z
  a  ░░ ▒▒ ▒▒
  b  ▓▓ ▓▓ ██"#)]
    Heat {
        #[arg(short, long)]
        width: Option<usize>,
    },

    /// table — aligned columns.
    /// input: {"headers": [...], "rows": [[...], ...]}
    #[command(after_help = r#"example:
  echo '{"headers": ["model", "elo", "win%"], "rows": [["gpt-5.2", "991", "50"]]}' | textplot table
    model   elo  win%
─────────────────────
  gpt-5.2   991    50"#)]
    Table,

    /// profile card — entity at a glance.
    /// input: {"name": "...", "metrics": [["label", value, min, max], ...]}
    #[command(after_help = r#"example:
  echo '{"name": "claude-opus-4.5", "metrics": [["elo", 995, 900, 1100], ["win rate", 43, 0, 100]]}' | textplot profile
  ╭─ claude-opus-4.5 ──────────────────
  │      elo  ··········●·····    995
  │ win rate  ······●·········     43
  ╰────────────────────────────────────"#)]
    Profile {
        #[arg(short, long)]
        width: Option<usize>,
        #[arg(short = 'D', long, num_args = 0..=1, default_missing_value = "1")]
        decimals: Option<usize>,
    },

    /// atomic bar — the building block.
    /// input: {"value": n, "max": m} or just two numbers
    #[command(after_help = r#"example:
  echo '[50, 100]' | textplot gauge
  ██████████░░░░░░░░░░"#)]
    Gauge {
        #[arg(short, long)]
        width: Option<usize>,
    },

    /// compare two values with delta arrow.
    /// input: {"a": n, "b": m} or [a, b]
    #[command(after_help = r#"example:
  echo '[40, 100]' | textplot cmp -l "before,after"
  before: 40  after: 100  ▲ 60"#)]
    Cmp {
        #[arg(short, long)]
        labels: Option<String>,
        #[arg(short = 'D', long, num_args = 0..=1, default_missing_value = "1")]
        decimals: Option<usize>,
    },
}

// --- input types ---

#[derive(Deserialize)]
#[serde(untagged)]
enum LabelValue {
    Tuple(String, f64),
    Array(Vec<serde_json::Value>),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum TripleInput {
    Tuple(String, f64, f64),
    Array(Vec<serde_json::Value>),
}

#[derive(Deserialize, Default)]
struct HeatInput {
    #[serde(default)]
    data: Vec<Vec<f64>>,
    rows: Option<Vec<String>>,
    cols: Option<Vec<String>>,
}

#[derive(Deserialize, Default)]
struct TableInput {
    #[serde(default)]
    headers: Vec<String>,
    #[serde(default)]
    rows: Vec<Vec<String>>,
}

#[derive(Deserialize, Default)]
struct ProfileInput {
    #[serde(default)]
    name: String,
    #[serde(default)]
    metrics: Vec<Vec<serde_json::Value>>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum GaugeInput {
    Object { value: f64, max: f64 },
    Array(Vec<f64>),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum CmpInput {
    Object { a: f64, b: f64 },
    Array(Vec<f64>),
}

fn read_stdin() -> String {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap_or_default();
    buf
}

// parsers: JSON -> owned data
fn parse_labeled(input: &str) -> Vec<(String, f64)> {
    let data: Vec<LabelValue> = serde_json::from_str(input).unwrap_or_default();
    data.into_iter().filter_map(|lv| match lv {
        LabelValue::Tuple(l, v) => Some((l, v)),
        LabelValue::Array(arr) if arr.len() >= 2 => {
            Some((arr[0].as_str()?.into(), arr[1].as_f64()?))
        }
        _ => None,
    }).collect()
}

fn parse_triple(input: &str) -> Vec<(String, f64, f64)> {
    let data: Vec<TripleInput> = serde_json::from_str(input).unwrap_or_default();
    data.into_iter().filter_map(|t| match t {
        TripleInput::Tuple(l, a, b) => Some((l, a, b)),
        TripleInput::Array(arr) if arr.len() >= 3 => {
            Some((arr[0].as_str()?.into(), arr[1].as_f64()?, arr[2].as_f64()?))
        }
        _ => None,
    }).collect()
}

fn parse_label_array(input: &str) -> Vec<(String, Vec<f64>)> {
    let data: Vec<Vec<serde_json::Value>> = serde_json::from_str(input).unwrap_or_default();
    data.into_iter().filter_map(|arr| {
        Some((arr.get(0)?.as_str()?.into(), arr.get(1)?.as_array()?.iter().filter_map(|v| v.as_f64()).collect()))
    }).collect()
}

fn parse_label_bools(input: &str) -> Vec<(String, Vec<bool>)> {
    let data: Vec<Vec<serde_json::Value>> = serde_json::from_str(input).unwrap_or_default();
    data.into_iter().filter_map(|arr| {
        Some((arr.get(0)?.as_str()?.into(), arr.get(1)?.as_array()?.iter().filter_map(|v| v.as_bool()).collect()))
    }).collect()
}

// converters: owned -> borrowed refs for library calls
fn as_labeled_refs(d: &[(String, f64)]) -> Vec<(&str, f64)> {
    d.iter().map(|(l, v)| (l.as_str(), *v)).collect()
}

fn as_triple_refs(d: &[(String, f64, f64)]) -> Vec<(&str, f64, f64)> {
    d.iter().map(|(l, a, b)| (l.as_str(), *a, *b)).collect()
}

fn as_array_refs(d: &[(String, Vec<f64>)]) -> Vec<(&str, &[f64])> {
    d.iter().map(|(l, v)| (l.as_str(), v.as_slice())).collect()
}

fn as_bools_refs(d: &[(String, Vec<bool>)]) -> Vec<(&str, &[bool])> {
    d.iter().map(|(l, v)| (l.as_str(), v.as_slice())).collect()
}

fn as_str_refs(v: &[String]) -> Vec<&str> {
    v.iter().map(|s| s.as_str()).collect()
}

fn as_str_rows(v: &[Vec<String>]) -> Vec<Vec<&str>> {
    v.iter().map(|r| r.iter().map(|s| s.as_str()).collect()).collect()
}

fn parse_floats(input: &str) -> Vec<f64> {
    serde_json::from_str(input).unwrap_or_default()
}

fn parse_labels(s: &str) -> (String, String) {
    let parts: Vec<&str> = s.split(',').collect();
    if parts.len() >= 2 {
        (parts[0].trim().to_string(), parts[1].trim().to_string())
    } else {
        ("A".to_string(), "B".to_string())
    }
}

fn parse_range(s: &str) -> Option<(f64, f64)> {
    let parts: Vec<&str> = s.split(',').collect();
    if parts.len() >= 2 {
        let lo = parts[0].trim().parse().ok()?;
        let hi = parts[1].trim().parse().ok()?;
        Some((lo, hi))
    } else {
        None
    }
}

fn parse_csv(s: &str) -> Vec<&str> {
    s.split(',').map(|x| x.trim()).collect()
}

fn resolve_size(width: Option<usize>, height: Option<usize>, dw: usize, dh: usize) -> Option<(usize, usize)> {
    match (width, height) {
        (Some(w), Some(h)) => Some((w, h)),
        (Some(w), None) => Some((w, dh)),
        (None, Some(h)) => Some((dw, h)),
        _ => None,
    }
}

fn main() {
    let cli = Cli::parse();
    let input = read_stdin();

    let output = match cli.command {
        Command::Bar { width, decimals } => {
            let d = parse_labeled(&input);
            bar(&as_labeled_refs(&d), width, decimals)
        }
        Command::Rank { baseline, width, decimals } => {
            let d = parse_labeled(&input);
            rank(&as_labeled_refs(&d), baseline, width, decimals)
        }
        Command::Diverge { width, decimals } => {
            let d = parse_labeled(&input);
            diverge(&as_labeled_refs(&d), width, decimals)
        }
        Command::Dual { labels, width, decimals } => {
            let d = parse_triple(&input);
            let l = labels.map(|s| parse_labels(&s));
            dual(&as_triple_refs(&d), l.as_ref().map(|(a, b)| (a.as_str(), b.as_str())), width, decimals)
        }
        Command::Stack { legend, width, decimals } => {
            let d = parse_label_array(&input);
            let l: Option<Vec<&str>> = legend.as_ref().map(|s| parse_csv(s));
            stack(&as_array_refs(&d), l.as_ref().map(|v| v.as_slice()), width, decimals)
        }
        Command::Dot { range, width, decimals } => {
            let d = parse_labeled(&input);
            dot(&as_labeled_refs(&d), range.and_then(|s| parse_range(&s)), width, decimals)
        }
        Command::Dist { width, decimals } => {
            dist(&parse_floats(&input), width, decimals)
        }
        Command::Spark => {
            spark(&parse_floats(&input))
        }
        Command::Seq { decimals } => {
            let d = parse_label_bools(&input);
            seq(&as_bools_refs(&d), decimals)
        }
        Command::Plot { width, height, decimals } => {
            plot(&parse_floats(&input), resolve_size(width, height, 36, 6), decimals)
        }
        Command::Scatter { axes, width, height, decimals } => {
            let d = parse_triple(&input);
            let a = axes.map(|s| parse_labels(&s));
            scatter(&as_triple_refs(&d), a.as_ref().map(|(x, y)| (x.as_str(), y.as_str())), resolve_size(width, height, 40, 12), decimals)
        }
        Command::Multi { headers, width, decimals } => {
            let d = parse_label_array(&input);
            let h: Option<Vec<&str>> = headers.as_ref().map(|s| parse_csv(s));
            multi(&as_array_refs(&d), h.as_ref().map(|v| v.as_slice()), width, decimals)
        }
        Command::Heat { width } => {
            let h: HeatInput = serde_json::from_str(&input).unwrap_or_default();
            let r = h.rows.as_ref().map(|v| as_str_refs(v));
            let c = h.cols.as_ref().map(|v| as_str_refs(v));
            heat(&h.data, r.as_deref(), c.as_deref(), width)
        }
        Command::Table => {
            let t: TableInput = serde_json::from_str(&input).unwrap_or_default();
            table(&as_str_refs(&t.headers), &as_str_rows(&t.rows))
        }
        Command::Profile { width, decimals } => {
            let p: ProfileInput = serde_json::from_str(&input).unwrap_or_default();
            let metrics: Vec<(String, f64, f64, f64)> = p.metrics.into_iter().filter_map(|arr| {
                if arr.len() < 4 { return None; }
                let l = arr[0].as_str().map(String::from)?;
                let v = arr[1].as_f64()?;
                let lo = arr[2].as_f64()?;
                let hi = arr[3].as_f64()?;
                Some((l, v, lo, hi))
            }).collect();
            let refs: Vec<(&str, f64, f64, f64)> = metrics.iter().map(|(l, v, lo, hi)| (l.as_str(), *v, *lo, *hi)).collect();
            profile(&p.name, &refs, width, decimals)
        }
        Command::Gauge { width } => {
            let w = width.unwrap_or(20);
            let g: GaugeInput = serde_json::from_str(&input).unwrap_or(GaugeInput::Array(vec![]));
            match g {
                GaugeInput::Object { value, max } => gauge(value, max, w),
                GaugeInput::Array(arr) if arr.len() >= 2 => gauge(arr[0], arr[1], w),
                _ => String::new(),
            }
        }
        Command::Cmp { labels, decimals } => {
            let c: CmpInput = serde_json::from_str(&input).unwrap_or(CmpInput::Array(vec![]));
            let lbls = labels.map(|s| parse_labels(&s));
            let lbls_ref = lbls.as_ref().map(|(a, b)| (a.as_str(), b.as_str()));
            match c {
                CmpInput::Object { a, b } => cmp(a, b, lbls_ref, decimals),
                CmpInput::Array(arr) if arr.len() >= 2 => cmp(arr[0], arr[1], lbls_ref, decimals),
                _ => String::new(),
            }
        }
    };

    println!("{}", output);
}
