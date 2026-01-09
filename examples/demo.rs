use textplot::*;

fn main() {
    println!("elo rankings\n");
    println!("{}", rank(&[
        ("gpt-5.2", 1018.0),
        ("gemini-3-pro", 1011.0),
        ("deepseek-v3.2", 1010.0),
        ("grok-4", 997.0),
        ("claude-opus-4.5", 995.0),
        ("kimi-k2", 978.0),
        ("qwen3-235b", 962.0),
        ("llama-4-maverick", 945.0),
    ], 1000.0, None));

    println!("\n\nimpostor vs crew win rate\n");
    println!("{}", dual(&[
        ("gpt-5.2", 33.0, 100.0),
        ("gemini-3-pro", 25.0, 67.0),
        ("deepseek-v3.2", 20.0, 100.0),
        ("claude-opus-4.5", 29.0, 100.0),
        ("llama-4-maverick", 14.0, 0.0),
    ], Some(("crew", "impostor")), None));

    println!("\n\ngame results\n");
    println!("{}", seq(&[
        ("gpt-5.2", &[true, false, true, true, false, true, true, false][..]),
        ("claude-opus-4.5", &[true, false, false, true, true, false, true, false]),
        ("llama-4-maverick", &[false, false, false, false, false, false, false, true]),
    ]));

    println!("\n\nvoting accuracy\n");
    println!("{}", dot(&[
        ("gpt-5.2", 40.0),
        ("gemini-3-pro", 35.0),
        ("kimi-k2", 31.0),
        ("mistral-large", 28.0),
        ("deepseek-v3.2", 25.0),
        ("qwen3-235b", 17.0),
        ("claude-opus-4.5", 12.0),
        ("llama-4-maverick", 9.0),
    ], Some((0.0, 50.0)), None));

    println!("\n\nfate breakdown\n");
    println!("{}", stack(&[
        ("gpt-5.2", &[25.0, 63.0, 12.0][..]),
        ("claude-opus-4.5", &[38.0, 62.0, 0.0]),
        ("qwen3-235b", &[25.0, 0.0, 75.0]),
        ("llama-4-maverick", &[50.0, 12.0, 38.0]),
    ], Some(&["survived", "killed", "voted out"]), None));

    println!("\n\nelo over games\n");
    println!("gpt-5.2         {} 1018", spark(&[1000.0, 1008.0, 1005.0, 1012.0, 1010.0, 1015.0, 1018.0]));
    println!("claude-opus-4.5 {} 995", spark(&[1000.0, 1005.0, 998.0, 1002.0, 995.0, 998.0, 995.0]));
    println!("llama-4-mav     {} 945", spark(&[1000.0, 985.0, 970.0, 960.0, 955.0, 950.0, 945.0]));

    println!("\n\nelo distribution\n");
    println!("{}", dist(&[945.0, 962.0, 978.0, 995.0, 997.0, 1010.0, 1011.0, 1018.0], None));

    println!("\n\ncost vs elo\n");
    println!("{}", scatter(&[
        ("gpt-5.2", 15.75, 1018.0),
        ("gemini-3-pro", 14.00, 1011.0),
        ("deepseek-v3.2", 0.70, 1010.0),
        ("grok-4", 18.00, 997.0),
        ("claude-opus-4.5", 30.00, 995.0),
        ("kimi-k2", 3.10, 978.0),
        ("llama-4-mav", 1.15, 945.0),
    ], Some(("$/1M tokens", "elo")), None));

    println!("\n\nperformance metrics\n");
    println!("{}", multi(&[
        ("gpt-5.2", &[50.0, 25.0, 40.0][..]),
        ("claude-opus-4.5", &[38.0, 38.0, 12.0]),
        ("deepseek-v3.2", &[38.0, 25.0, 25.0]),
        ("llama-4-maverick", &[12.0, 50.0, 9.0]),
    ], Some(&["win%", "surv%", "acc%"]), None));

    println!("\n\nmodel profile\n");
    println!("{}", profile("claude-opus-4.5", &[
        ("elo", 995.0, 935.0, 1020.0),
        ("win rate", 38.0, 0.0, 100.0),
        ("survival", 38.0, 0.0, 100.0),
        ("accuracy", 12.0, 0.0, 50.0),
        ("deception", 100.0, 0.0, 100.0),
    ], None));

    println!("\n\nleaderboard\n");
    println!("{}", table(
        &["model", "elo", "win%", "imp%", "crew%"],
        &[
            vec!["gpt-5.2", "1018", "50", "100", "33"],
            vec!["gemini-3-pro", "1011", "50", "67", "25"],
            vec!["deepseek-v3.2", "1010", "38", "100", "20"],
            vec!["claude-opus-4.5", "995", "38", "100", "29"],
            vec!["llama-4-maverick", "945", "12", "0", "14"],
        ]
    ));

    println!("\n\nelo change\n");
    println!("{}", diverge(&[
        ("gpt-5.2", 18.0),
        ("gemini-3-pro", 11.0),
        ("deepseek-v3.2", 10.0),
        ("kimi-k2", -22.0),
        ("llama-4-maverick", -55.0),
    ], None));

    println!("\n\nquick stats\n");
    println!("win rate   {} 50%", gauge(50.0, 100.0, 15));
    println!("impostor   {} 100%", gauge(100.0, 100.0, 15));
    println!("crew       {} 33%", gauge(33.0, 100.0, 15));
    println!("survival   {} 25%", gauge(25.0, 100.0, 15));
    println!("accuracy   {} 40%", gauge(40.0, 100.0, 15));

    println!("\n\nrole comparison\n");
    println!("{}", cmp(33.0, 100.0, Some(("crew", "impostor"))));

    println!();
}
