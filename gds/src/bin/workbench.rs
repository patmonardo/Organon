use gds::collections::dataframe::workbench::dataframe_workbench_tracks;
use gds::collections::dataset::workbench::dataset_workbench_tracks;
use std::collections::BTreeSet;
use std::io::{self, Write};
use std::process::Command;

fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("dataframe") => {
            let tracks: Vec<_> = dataframe_workbench_tracks()
                .iter()
                .map(|track| Track {
                    id: track.id,
                    title: track.title,
                    focus: track.focus,
                    exemplar: track.exemplar,
                    status: track.status,
                })
                .collect();
            collections(
                "dataframe",
                "DataFrame Collections Workbench",
                &tracks,
                args,
            );
        }
        Some("dataset") => {
            let tracks: Vec<_> = dataset_workbench_tracks()
                .iter()
                .map(|track| Track {
                    id: track.id,
                    title: track.title,
                    focus: track.focus,
                    exemplar: track.exemplar,
                    status: track.status,
                })
                .collect();
            collections("dataset", "Dataset Collections Workbench", &tracks, args);
        }
        Some("models") => models::run(args),
        Some("nlp") => nlp::run(args),
        None | Some("help" | "--help" | "-h") => print_help(),
        Some(other) => usage_error(&format!("unknown workbench: {other}"), print_help),
    }
}

fn print_help() {
    println!("Usage: cargo run -p gds --features workbench --bin workbench -- <dataframe|dataset|models|nlp> [command]");
    println!("Use <workbench> --help for available commands. A workbench without a command opens its menu.");
}

fn usage_error(message: &str, help: impl FnOnce()) -> ! {
    eprintln!("{message}");
    help();
    std::process::exit(2);
}

fn interactive_menu(title: &str, list: impl Fn(), run: impl Fn(&str)) {
    loop {
        println!("{title}\n");
        list();
        println!("\nSelect a number, ID, or batch (1,3-5). Commands: l=list, q=quit");
        print!("> ");
        let _ = io::stdout().flush();

        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(0) => break,
            Ok(_) => {}
            Err(err) => {
                eprintln!("failed to read selection: {err}");
                std::process::exit(2);
            }
        }

        let input = input.trim();
        match input.to_ascii_lowercase().as_str() {
            "q" | "quit" => {
                println!("bye");
                break;
            }
            "" | "l" | "list" => {}
            _ => run(input),
        }
    }
}

fn run_selection<T>(
    selection: &str,
    entries: &[T],
    id: impl Fn(&T) -> &'static str,
    run: impl Fn(&str),
) {
    if let Some(indices) = parse_index_selection(selection, entries.len()) {
        for index in indices {
            run(id(&entries[index - 1]));
        }
    } else {
        for token in split_tokens(selection) {
            run(token);
        }
    }
}

fn split_tokens(input: &str) -> Vec<&str> {
    input
        .split(',')
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .collect()
}

fn parse_index_selection(input: &str, max: usize) -> Option<Vec<usize>> {
    let tokens = split_tokens(input);
    if tokens.is_empty() {
        return None;
    }

    let mut selected = BTreeSet::new();

    for token in tokens {
        if let Some((left, right)) = token.split_once('-') {
            let start = left.trim().parse::<usize>().ok()?;
            let end = right.trim().parse::<usize>().ok()?;
            if start == 0 || end == 0 || start > max || end > max {
                return None;
            }
            let (lo, hi) = if start <= end {
                (start, end)
            } else {
                (end, start)
            };
            for value in lo..=hi {
                selected.insert(value);
            }
        } else {
            let index = token.parse::<usize>().ok()?;
            if index == 0 || index > max {
                return None;
            }
            selected.insert(index);
        }
    }

    Some(selected.into_iter().collect())
}

struct Track {
    id: &'static str,
    title: &'static str,
    focus: &'static str,
    exemplar: &'static str,
    status: &'static str,
}

fn collections(area: &str, title: &str, tracks: &[Track], mut args: impl Iterator<Item = String>) {
    let help = || {
        println!("Usage: cargo run -p gds --features workbench --bin workbench -- {area} [menu|list|run <selection>]");
        println!(
            "Selection accepts IDs, numbers, comma-separated lists, and ranges such as 1,3-5."
        );
    };
    let list = || {
        println!("Tracks:");
        for (index, track) in tracks.iter().enumerate() {
            println!(
                "  {}. {} [{}] - {}",
                index + 1,
                track.title,
                track.id,
                track.status
            );
            println!("     focus: {}", track.focus);
        }
    };
    let run = |selection: &str| {
        run_selection(
            selection,
            tracks,
            |track| track.id,
            |id| {
                if let Some(track) = tracks.iter().find(|track| track.id == id) {
                    run_track(track);
                } else {
                    eprintln!("unknown track id: {id}");
                    list();
                }
            },
        );
    };

    match args.next().as_deref() {
        None | Some("menu") => interactive_menu(title, list, run),
        Some("list") => list(),
        Some("run") => match args.next() {
            Some(selection) => run(&selection),
            None => usage_error("missing selection", help),
        },
        Some("help" | "--help" | "-h") => help(),
        Some(other) => usage_error(&format!("unknown command: {other}"), help),
    }
}

fn run_track(track: &Track) {
    let Some(example) = example_name(track.exemplar) else {
        eprintln!("invalid exemplar path: {}", track.exemplar);
        return;
    };

    println!();
    println!("running: {} ({})", track.id, track.title);
    println!("focus: {}", track.focus);
    println!("example: {example}");

    let status = Command::new("cargo")
        .arg("run")
        .arg("--example")
        .arg(example)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status();

    match status {
        Ok(status) if status.success() => {
            println!("completed: {}", track.id);
        }
        Ok(status) => {
            eprintln!("example exited with status: {status}");
        }
        Err(err) => {
            eprintln!("failed to launch cargo: {err}");
        }
    }
    println!();
}

fn example_name(exemplar: &str) -> Option<&str> {
    exemplar
        .strip_prefix("examples/")
        .and_then(|s| s.strip_suffix(".rs"))
}

mod models {
    use super::{interactive_menu, run_selection, usage_error};
    use gds::ml::workbench::models::*;
    use serde_json::Value;

    struct ModelWorkbenchCommand {
        id: &'static str,
        group: &'static str,
        title: &'static str,
    }

    const MODEL_COMMANDS: &[ModelWorkbenchCommand] = &[
        ModelWorkbenchCommand {
            id: "fixtures",
            group: "Catalog",
            title: "Show shared fixtures",
        },
        ModelWorkbenchCommand {
            id: "logistic-demo",
            group: "Classification",
            title: "Binary logistic baseline",
        },
        ModelWorkbenchCommand {
            id: "logistic-three-class-demo",
            group: "Classification",
            title: "Three-class logistic",
        },
        ModelWorkbenchCommand {
            id: "logistic-three-class-overlap-demo",
            group: "Classification",
            title: "Three-class overlap logistic",
        },
        ModelWorkbenchCommand {
            id: "logistic-three-class-large-demo",
            group: "Classification",
            title: "Large noisy three-class logistic",
        },
        ModelWorkbenchCommand {
            id: "mlp-demo",
            group: "Classification",
            title: "MLP binary classifier",
        },
        ModelWorkbenchCommand {
            id: "mlp-three-class-demo",
            group: "Classification",
            title: "MLP three-class",
        },
        ModelWorkbenchCommand {
            id: "mlp-three-class-overlap-demo",
            group: "Classification",
            title: "MLP three-class overlap",
        },
        ModelWorkbenchCommand {
            id: "mlp-three-class-large-demo",
            group: "Classification",
            title: "MLP three-class large",
        },
        ModelWorkbenchCommand {
            id: "logistic-vs-mlp-overlap-comparison",
            group: "Comparisons",
            title: "Logistic vs MLP overlap",
        },
        ModelWorkbenchCommand {
            id: "tree-vs-random-forest-demo",
            group: "Comparisons",
            title: "Tree vs Random Forest",
        },
        ModelWorkbenchCommand {
            id: "svm-demo",
            group: "SVM",
            title: "SVM demo",
        },
        ModelWorkbenchCommand {
            id: "svm-linear-vs-rbf-comparison",
            group: "SVM",
            title: "Linear vs RBF SVM",
        },
        ModelWorkbenchCommand {
            id: "svm-nonlinear-comparison",
            group: "SVM",
            title: "Nonlinear XOR SVM comparison",
        },
        ModelWorkbenchCommand {
            id: "svm-rbf-sweep",
            group: "SVM",
            title: "RBF sweep",
        },
        ModelWorkbenchCommand {
            id: "mlp-three-class-sweep",
            group: "Sweeps",
            title: "MLP three-class sweep",
        },
        ModelWorkbenchCommand {
            id: "logistic-sweep",
            group: "Sweeps",
            title: "Logistic sweep",
        },
        ModelWorkbenchCommand {
            id: "linear-sweep",
            group: "Sweeps",
            title: "Linear sweep",
        },
        ModelWorkbenchCommand {
            id: "linear-demo",
            group: "Regression",
            title: "Linear regression demo",
        },
        ModelWorkbenchCommand {
            id: "node-classification-preview",
            group: "Node Tasks",
            title: "Node classification preview",
        },
        ModelWorkbenchCommand {
            id: "node-classification-metrics",
            group: "Node Tasks",
            title: "Node classification metrics",
        },
        ModelWorkbenchCommand {
            id: "node-regression-split-preview",
            group: "Node Tasks",
            title: "Node regression split preview",
        },
        ModelWorkbenchCommand {
            id: "node-regression-preview",
            group: "Node Tasks",
            title: "Node regression preview",
        },
        ModelWorkbenchCommand {
            id: "node-regression-metrics",
            group: "Node Tasks",
            title: "Node regression metrics",
        },
        ModelWorkbenchCommand {
            id: "large-logistic-benchmark",
            group: "Benchmarks",
            title: "Large logistic benchmark",
        },
        ModelWorkbenchCommand {
            id: "large-linear-benchmark",
            group: "Benchmarks",
            title: "Large linear benchmark",
        },
    ];

    pub(super) fn run(mut args: impl Iterator<Item = String>) {
        let command = args.next();
        let selection = args.next();
        let is_verbose = |arg: &str| matches!(arg, "--verbose" | "-v");
        let verbose =
            selection.as_deref().is_some_and(is_verbose) || args.any(|arg| is_verbose(&arg));

        let run = |selection: &str| {
            run_selection(
                selection,
                MODEL_COMMANDS,
                |command| command.id,
                |id| {
                    run_command(id, verbose);
                },
            );
        };

        match command.as_deref() {
            None | Some("menu") => interactive_menu("ML Models Workbench", print_command_menu, run),
            Some("run") => match selection.as_deref() {
                Some(selection) => run(selection),
                None => usage_error("missing selection", print_help),
            },
            Some("help" | "--help" | "-h") => print_help(),
            Some(other) => {
                if !dispatch_command(other, verbose) {
                    usage_error(&format!("unknown command: {other}"), print_help);
                }
            }
        }
    }

    fn print_command_menu() {
        println!("Commands:");
        for (index, cmd) in MODEL_COMMANDS.iter().enumerate() {
            println!("  {}. {} [{}]", index + 1, cmd.title, cmd.id);
            println!("     group: {}", cmd.group);
        }
    }

    fn run_command(command: &str, verbose: bool) {
        println!();
        println!("running: {command}");
        if !dispatch_command(command, verbose) {
            eprintln!("unknown command: {command}");
        }
        println!();
    }

    fn dispatch_command(command: &str, verbose: bool) -> bool {
        match command {
            "list" => print_json(available_experiments()),
            "fixtures" => print_json(fixture_catalog()),
            "logistic-demo" => print_json(run_logistic_demo()),
            "logistic-three-class-demo" => print_json(run_logistic_three_class_demo()),
            "logistic-three-class-overlap-demo" => {
                print_json(run_logistic_three_class_overlap_demo())
            }
            "logistic-three-class-large-demo" => print_json(run_logistic_three_class_large_demo()),
            "mlp-demo" => print_json(run_mlp_demo()),
            "mlp-three-class-demo" => print_json(run_mlp_three_class_demo()),
            "mlp-three-class-overlap-demo" => print_json(run_mlp_three_class_overlap_demo()),
            "mlp-three-class-large-demo" => print_json(run_mlp_three_class_large_demo()),
            "logistic-vs-mlp-overlap-comparison" => {
                print_json(run_logistic_vs_mlp_overlap_comparison())
            }
            "tree-vs-random-forest-demo" => print_json(run_tree_vs_random_forest_demo()),
            "svm-demo" => print_json(run_svm_demo()),
            "svm-linear-vs-rbf-comparison" => print_json(run_svm_linear_vs_rbf_comparison()),
            "svm-nonlinear-comparison" => print_json(run_svm_nonlinear_comparison()),
            "svm-rbf-sweep" => print_json(run_svm_rbf_sweep()),
            "mlp-three-class-sweep" => print_json(run_mlp_three_class_sweep()),
            "linear-demo" => print_json(run_linear_demo()),
            "logistic-sweep" => print_json(run_logistic_sweep()),
            "linear-sweep" => print_json(run_linear_sweep()),
            "node-classification-preview" => print_json(run_node_classification_preview()),
            "node-classification-metrics" => print_json(run_node_classification_metrics()),
            "node-regression-split-preview" => print_json(run_node_regression_split_preview()),
            "node-regression-preview" => print_json(run_node_regression_preview()),
            "node-regression-metrics" => print_json(run_node_regression_metrics()),
            "large-logistic-benchmark" => {
                print_json(run_large_logistic_benchmark_with_verbose(verbose))
            }
            "large-linear-benchmark" => {
                print_json(run_large_linear_benchmark_with_verbose(verbose))
            }
            _ => return false,
        }

        true
    }

    fn print_json<T>(value: T)
    where
        T: serde::Serialize,
    {
        let json_value = serde_json::to_value(value).expect("workbench output should serialize");
        let mut out = String::new();
        write_pretty_json_no_scientific(&json_value, 0, &mut out);
        println!("{out}");
    }

    fn write_pretty_json_no_scientific(value: &Value, indent: usize, out: &mut String) {
        match value {
            Value::Null => out.push_str("null"),
            Value::Bool(boolean) => out.push_str(if *boolean { "true" } else { "false" }),
            Value::Number(number) => out.push_str(&format_json_number(number)),
            Value::String(string) => {
                let encoded =
                    serde_json::to_string(string).expect("string encoding for JSON should succeed");
                out.push_str(&encoded);
            }
            Value::Array(items) => {
                if items.is_empty() {
                    out.push_str("[]");
                    return;
                }

                out.push('[');
                out.push('\n');
                for (index, item) in items.iter().enumerate() {
                    out.push_str(&"  ".repeat(indent + 1));
                    write_pretty_json_no_scientific(item, indent + 1, out);
                    if index + 1 != items.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                out.push_str(&"  ".repeat(indent));
                out.push(']');
            }
            Value::Object(map) => {
                if map.is_empty() {
                    out.push_str("{}");
                    return;
                }

                out.push('{');
                out.push('\n');
                let len = map.len();
                for (index, (key, item)) in map.iter().enumerate() {
                    out.push_str(&"  ".repeat(indent + 1));
                    let encoded_key = serde_json::to_string(key)
                        .expect("object key encoding for JSON should succeed");
                    out.push_str(&encoded_key);
                    out.push_str(": ");
                    write_pretty_json_no_scientific(item, indent + 1, out);
                    if index + 1 != len {
                        out.push(',');
                    }
                    out.push('\n');
                }
                out.push_str(&"  ".repeat(indent));
                out.push('}');
            }
        }
    }

    fn format_json_number(number: &serde_json::Number) -> String {
        if number.is_i64() || number.is_u64() {
            return number.to_string();
        }

        let value = number
            .as_f64()
            .expect("JSON float should always be representable as f64");
        if !value.is_finite() {
            return "null".to_string();
        }

        let mut fixed = format!("{value:.12}");
        while fixed.ends_with('0') {
            fixed.pop();
        }
        if fixed.ends_with('.') {
            fixed.push('0');
        }
        if fixed == "-0.0" || fixed == "-0" {
            return "0.0".to_string();
        }
        if fixed.is_empty() {
            return "0.0".to_string();
        }

        fixed
    }

    fn print_help() {
        println!("Usage: cargo run -p gds --features workbench --bin workbench -- models [menu|list|run <selection>|<command>] [--verbose|-v]");
        println!(
            "Selection accepts IDs, numbers, comma-separated lists, and ranges such as 1,3-5."
        );
        print_command_menu();
    }
}

mod nlp {
    use super::{interactive_menu, run_selection, usage_error};
    use gds::ml::workbench::nlp::available_experiments;
    use gds::ml::workbench::nlp::run_classify_preview;
    use gds::ml::workbench::nlp::run_cluster_preview;
    use gds::ml::workbench::nlp::run_decision_tree_experiment;
    use gds::ml::workbench::nlp::run_featstruct_preview;
    use gds::ml::workbench::nlp::run_inference_preview;
    use gds::ml::workbench::nlp::run_logic_preview;
    use gds::ml::workbench::nlp::run_logic_processor_preview;
    use gds::ml::workbench::nlp::NlpWorkbenchExperiment;

    pub(super) fn run(mut args: impl Iterator<Item = String>) {
        let run = |selection: &str| {
            let experiments = available_experiments();
            run_selection(
                selection,
                experiments,
                |experiment| experiment.id,
                |id| {
                    if let Some(experiment) =
                        experiments.iter().find(|experiment| experiment.id == id)
                    {
                        run_experiment(experiment);
                    } else {
                        eprintln!("unknown experiment id: {id}");
                    }
                },
            );
        };

        match args.next().as_deref() {
            None | Some("menu") => {
                interactive_menu("NLP Semantic Workbench", print_experiment_menu, run);
            }
            Some("list") => print_json(available_experiments()),
            Some("run") => match args.next() {
                Some(selection) => run(&selection),
                None => usage_error("missing selection", print_help),
            },
            Some("help" | "--help" | "-h") => print_help(),
            Some(other) => {
                if !dispatch_nlp(other) {
                    usage_error(&format!("unknown command: {other}"), print_help);
                }
            }
        }
    }

    fn print_experiment_menu() {
        println!("Experiments:");
        for (index, exp) in available_experiments().iter().enumerate() {
            println!("  {}. {} [{}]", index + 1, exp.name, exp.id);
            println!("     focus: {}", exp.focus);
        }
    }

    fn run_experiment(exp: &NlpWorkbenchExperiment) {
        println!();
        println!("running: {}", exp.id);
        println!("name: {}", exp.name);
        println!("focus: {}", exp.focus);
        if !dispatch_nlp(exp.id) {
            eprintln!("unsupported experiment id: {}", exp.id);
        }
        println!();
    }

    fn dispatch_nlp(command: &str) -> bool {
        match command {
            "logic-preview" => print_json(run_logic_preview()),
            "inference-preview" => print_json(run_inference_preview()),
            "featstruct-preview" => print_json(run_featstruct_preview()),
            "classify-preview" => print_json(run_classify_preview()),
            "cluster-preview" => print_json(run_cluster_preview()),
            "decision-tree-experiment" => print_json(run_decision_tree_experiment()),
            "logic-processor-preview" => print_json(run_logic_processor_preview()),
            _ => return false,
        }
        true
    }

    fn print_json<T>(value: T)
    where
        T: serde::Serialize,
    {
        let json_value =
            serde_json::to_value(value).expect("nlp workbench output should serialize");
        let json = serde_json::to_string_pretty(&json_value)
            .expect("nlp workbench output should serialize");
        println!("{json}");
    }

    fn print_help() {
        println!(
            "Usage: cargo run -p gds --features workbench --bin workbench -- nlp [menu|list|run <selection>|<command>]"
        );
        println!(
            "Selection accepts IDs, numbers, comma-separated lists, and ranges such as 1,3-5."
        );
        print_experiment_menu();
    }
}
