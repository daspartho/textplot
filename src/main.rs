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
      alpha  ████████████████████  42.0
       beta  ████████████▊         27.0"#)]
    Bar {
        #[arg(short, long)]
        width: Option<usize>,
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
    },

    /// dot plot — values on a scale.
    /// input: [["label", value], ...]
    #[command(after_help = r#"example:
  echo '[["mistral", 42], ["alpha", 22]]' | textplot dot
  mistral  ·······················●····  42.0
    alpha  ···········●················  22.0
           22                        42"#)]
    Dot {
        #[arg(short, long)]
        range: Option<String>,
        #[arg(short, long)]
        width: Option<usize>,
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
  qwen3-235b  ■■□■□■■  5/7  71.4%"#)]
    Seq,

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
    },

    /// parallel bars — multiple metrics per row.
    /// input: [["label", [v1, v2, ...]], ...]
    #[command(after_help = r#"example:
  echo '[["gpt-5.2", [43, 14, 22]]]' | textplot multi -H "win%,surv%,acc%"
             win%     surv%    acc%
  gpt-5.2  ████░░  43%  █░░░  14%  ██░░  22%"#)]
    Multi {
        #[arg(short = 'H', long)]
        headers: Option<String>,
        #[arg(short, long)]
        width: Option<usize>,
    },

    /// heatmap — 2d intensity grid.
    /// input: {"data": [[v, ...], ...], "rows": [...], "cols": [...]}
    #[command(after_help = r#"example:
  echo '{"data": [[1,2,3], [4,5,6]], "rows": ["a","b"], "cols": ["x","y","z"]}' | textplot heat
     xy z
  a  ░░▒▒▓▓
  b  ▓▓████"#)]
    Heat,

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
    },

    /// atomic bar — the building block.
    /// input: {"value": n, "max": m} or just two numbers
    #[command(after_help = r#"example:
  echo '[50, 100]' | textplot gauge
  ██████████░░░░░░░░░░"#)]
    Gauge {
        #[arg(short, long, default_value = "20")]
        width: usize,
    },

    /// compare two values with delta arrow.
    /// input: {"a": n, "b": m} or [a, b]
    #[command(after_help = r#"example:
  echo '[40, 100]' | textplot cmp -l "before,after"
  before: 40  after: 100  ▲ 60"#)]
    Cmp {
        #[arg(short, long)]
        labels: Option<String>,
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

#[derive(Deserialize)]
struct HeatInput {
    data: Vec<Vec<f64>>,
    rows: Option<Vec<String>>,
    cols: Option<Vec<String>>,
}

#[derive(Deserialize)]
struct TableInput {
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
}

#[derive(Deserialize)]
struct ProfileInput {
    name: String,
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

fn parse_label_value(input: &str) -> Vec<(String, f64)> {
    let data: Vec<LabelValue> = serde_json::from_str(input).unwrap_or_default();
    data.into_iter().filter_map(|lv| match lv {
        LabelValue::Tuple(l, v) => Some((l, v)),
        LabelValue::Array(arr) if arr.len() >= 2 => {
            let l = arr[0].as_str().map(String::from)?;
            let v = arr[1].as_f64()?;
            Some((l, v))
        }
        _ => None,
    }).collect()
}

fn parse_triple(input: &str) -> Vec<(String, f64, f64)> {
    let data: Vec<TripleInput> = serde_json::from_str(input).unwrap_or_default();
    data.into_iter().filter_map(|t| match t {
        TripleInput::Tuple(l, a, b) => Some((l, a, b)),
        TripleInput::Array(arr) if arr.len() >= 3 => {
            let l = arr[0].as_str().map(String::from)?;
            let a = arr[1].as_f64()?;
            let b = arr[2].as_f64()?;
            Some((l, a, b))
        }
        _ => None,
    }).collect()
}

fn parse_label_values(input: &str) -> Vec<(String, Vec<f64>)> {
    let data: Vec<Vec<serde_json::Value>> = serde_json::from_str(input).unwrap_or_default();
    data.into_iter().filter_map(|arr| {
        if arr.len() < 2 { return None; }
        let label = arr[0].as_str().map(String::from)?;
        let vals: Vec<f64> = arr[1].as_array()?
            .iter().filter_map(|v| v.as_f64()).collect();
        Some((label, vals))
    }).collect()
}

fn parse_label_bools(input: &str) -> Vec<(String, Vec<bool>)> {
    let data: Vec<Vec<serde_json::Value>> = serde_json::from_str(input).unwrap_or_default();
    data.into_iter().filter_map(|arr| {
        if arr.len() < 2 { return None; }
        let label = arr[0].as_str().map(String::from)?;
        let vals: Vec<bool> = arr[1].as_array()?
            .iter().filter_map(|v| v.as_bool()).collect();
        Some((label, vals))
    }).collect()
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

fn main() {
    let cli = Cli::parse();
    let input = read_stdin();

    let output = match cli.command {
        Command::Bar { width } => {
            let data = parse_label_value(&input);
            let refs: Vec<(&str, f64)> = data.iter().map(|(l, v)| (l.as_str(), *v)).collect();
            bar(&refs, width)
        }

        Command::Rank { baseline, width } => {
            let data = parse_label_value(&input);
            let refs: Vec<(&str, f64)> = data.iter().map(|(l, v)| (l.as_str(), *v)).collect();
            rank(&refs, baseline, width)
        }

        Command::Diverge { width } => {
            let data = parse_label_value(&input);
            let refs: Vec<(&str, f64)> = data.iter().map(|(l, v)| (l.as_str(), *v)).collect();
            diverge(&refs, width)
        }

        Command::Dual { labels, width } => {
            let data = parse_triple(&input);
            let refs: Vec<(&str, f64, f64)> = data.iter().map(|(l, a, b)| (l.as_str(), *a, *b)).collect();
            let lbls = labels.map(|s| parse_labels(&s));
            let lbls_ref = lbls.as_ref().map(|(a, b)| (a.as_str(), b.as_str()));
            dual(&refs, lbls_ref, width)
        }

        Command::Stack { legend, width } => {
            let data = parse_label_values(&input);
            let refs: Vec<(&str, &[f64])> = data.iter().map(|(l, v)| (l.as_str(), v.as_slice())).collect();
            let leg: Option<Vec<&str>> = legend.as_ref().map(|s| s.split(',').map(|x| x.trim()).collect());
            let leg_ref: Option<&[&str]> = leg.as_ref().map(|v| v.as_slice());
            stack(&refs, leg_ref, width)
        }

        Command::Dot { range, width } => {
            let data = parse_label_value(&input);
            let refs: Vec<(&str, f64)> = data.iter().map(|(l, v)| (l.as_str(), *v)).collect();
            let r = range.and_then(|s| parse_range(&s));
            dot(&refs, r, width)
        }

        Command::Dist { width } => {
            let data = parse_floats(&input);
            dist(&data, width)
        }

        Command::Spark => {
            let data = parse_floats(&input);
            spark(&data)
        }

        Command::Seq => {
            let data = parse_label_bools(&input);
            let refs: Vec<(&str, &[bool])> = data.iter().map(|(l, v)| (l.as_str(), v.as_slice())).collect();
            seq(&refs)
        }

        Command::Plot { width, height } => {
            let data = parse_floats(&input);
            let size = match (width, height) {
                (Some(w), Some(h)) => Some((w, h)),
                (Some(w), None) => Some((w, 6)),
                (None, Some(h)) => Some((36, h)),
                _ => None,
            };
            plot(&data, size)
        }

        Command::Scatter { axes, width, height } => {
            let data = parse_triple(&input);
            let refs: Vec<(&str, f64, f64)> = data.iter().map(|(l, x, y)| (l.as_str(), *x, *y)).collect();
            let ax = axes.map(|s| parse_labels(&s));
            let ax_ref = ax.as_ref().map(|(x, y)| (x.as_str(), y.as_str()));
            let size = match (width, height) {
                (Some(w), Some(h)) => Some((w, h)),
                (Some(w), None) => Some((w, 12)),
                (None, Some(h)) => Some((40, h)),
                _ => None,
            };
            scatter(&refs, ax_ref, size)
        }

        Command::Multi { headers, width } => {
            let data = parse_label_values(&input);
            let refs: Vec<(&str, &[f64])> = data.iter().map(|(l, v)| (l.as_str(), v.as_slice())).collect();
            let h: Option<Vec<&str>> = headers.as_ref().map(|s| s.split(',').map(|x| x.trim()).collect());
            let h_ref: Option<&[&str]> = h.as_ref().map(|v| v.as_slice());
            multi(&refs, h_ref, width)
        }

        Command::Heat => {
            let h: HeatInput = serde_json::from_str(&input).unwrap_or(HeatInput {
                data: vec![],
                rows: None,
                cols: None,
            });
            let rows_ref: Option<Vec<&str>> = h.rows.as_ref().map(|v| v.iter().map(|s| s.as_str()).collect());
            let cols_ref: Option<Vec<&str>> = h.cols.as_ref().map(|v| v.iter().map(|s| s.as_str()).collect());
            heat(&h.data, rows_ref.as_ref().map(|v| v.as_slice()), cols_ref.as_ref().map(|v| v.as_slice()))
        }

        Command::Table => {
            let t: TableInput = serde_json::from_str(&input).unwrap_or(TableInput {
                headers: vec![],
                rows: vec![],
            });
            let h_ref: Vec<&str> = t.headers.iter().map(|s| s.as_str()).collect();
            let r_ref: Vec<Vec<&str>> = t.rows.iter().map(|r| r.iter().map(|s| s.as_str()).collect()).collect();
            table(&h_ref, &r_ref)
        }

        Command::Profile { width } => {
            let p: ProfileInput = serde_json::from_str(&input).unwrap_or(ProfileInput {
                name: String::new(),
                metrics: vec![],
            });
            let metrics: Vec<(String, f64, f64, f64)> = p.metrics.into_iter().filter_map(|arr| {
                if arr.len() < 4 { return None; }
                let l = arr[0].as_str().map(String::from)?;
                let v = arr[1].as_f64()?;
                let lo = arr[2].as_f64()?;
                let hi = arr[3].as_f64()?;
                Some((l, v, lo, hi))
            }).collect();
            let refs: Vec<(&str, f64, f64, f64)> = metrics.iter().map(|(l, v, lo, hi)| (l.as_str(), *v, *lo, *hi)).collect();
            profile(&p.name, &refs, width)
        }

        Command::Gauge { width } => {
            let g: GaugeInput = serde_json::from_str(&input).unwrap_or(GaugeInput::Array(vec![]));
            match g {
                GaugeInput::Object { value, max } => gauge(value, max, width),
                GaugeInput::Array(arr) if arr.len() >= 2 => gauge(arr[0], arr[1], width),
                _ => String::new(),
            }
        }

        Command::Cmp { labels } => {
            let c: CmpInput = serde_json::from_str(&input).unwrap_or(CmpInput::Array(vec![]));
            let lbls = labels.map(|s| parse_labels(&s));
            let lbls_ref = lbls.as_ref().map(|(a, b)| (a.as_str(), b.as_str()));
            match c {
                CmpInput::Object { a, b } => cmp(a, b, lbls_ref),
                CmpInput::Array(arr) if arr.len() >= 2 => cmp(arr[0], arr[1], lbls_ref),
                _ => String::new(),
            }
        }
    };

    println!("{}", output);
}
