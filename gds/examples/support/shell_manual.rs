use std::{collections::BTreeMap, error::Error, fs, path::Path};

use gds::shell::ShellComponent;
use serde_json::{json, Value};

use crate::shell_guide::guides;

pub fn manual(args: &[String]) -> Result<(), Box<dyn Error>> {
    let components = ShellComponent::all();
    let guides = guides()?;
    let mut index: BTreeMap<String, String> =
        serde_json::from_str(include_str!("../../Doctrine/DATASET/shell-index.json"))?;
    for guide in &guides {
        guide.plan()?;
        for call in &guide.calls {
            index.insert(call.name.clone(), call.purpose.clone());
        }
    }
    if components.len() != index.len() || components.iter().any(|c| !index.contains_key(c.name())) {
        return Err("Check Doctrine/DATASET/shell-index.json against ShellComponent::all()".into());
    }
    match args {
        [flag] if flag == "--record" || flag == "--check" => {
            let rows: Vec<_> = components
                .iter()
                .map(|c| {
                    json!({
                        "name": c.name(),
                        "kind": c.kind().as_str(),
                        "intension": c.intension().map(|i| i.as_str()),
                        "modes": c.modes().iter().map(|m| m.as_str()).collect::<Vec<_>>(),
                    })
                })
                .collect();
            let path = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("fixtures/collections/shell/shell_components.json");
            if flag == "--record" {
                fs::write(&path, serde_json::to_string_pretty(&rows)? + "\n")?;
            } else if serde_json::from_str::<Vec<Value>>(&fs::read_to_string(&path)?)? != rows {
                return Err("Shell registry changed. Review and refresh with --record.".into());
            }
            println!(
                "{} Components · {} guides · {}",
                rows.len(),
                guides.len(),
                path.display()
            );
        }
        [flag] if flag == "--list" => {
            println!("SHELL COMPONENTS\n  bash gds/Doctrine/workbench.sh man NAME\n");
            for guide in &guides {
                let command = if guide.id == "referrals" {
                    "/automation?pipeline=referrals".to_string()
                } else {
                    format!("bash gds/Doctrine/workbench.sh run {}", guide.id)
                };
                println!("  {command:<46} {}", guide.title);
            }
            println!();
            for c in components {
                println!("  {:<30} {}", c.name(), index[c.name()]);
            }
        }
        [flag, name] if flag == "--man" => {
            let c = ShellComponent::named(name)
                .ok_or_else(|| format!("Unknown Shell Component {name}"))?;
            let name = c.canonical_name();
            println!(
                "NAME\n  {}  ({})\n\nMODES\n  {}",
                name,
                c.kind().as_str(),
                modes(c)
            );
            println!("\nDESCRIPTION\n  {}", index[name]);
            for guide in guides {
                let Some(call) = guide.calls.iter().find(|call| call.name == name) else {
                    continue;
                };
                println!(
                    "\nSYNOPSIS (Component, mode, settings)\n  {} {} {}",
                    name,
                    call.mode,
                    json!(call.settings)
                );
                println!("\nINPUT\n  {}\n\nOPTIONS", guide.input);
                if call.options.is_empty() {
                    println!("  Use the defaults.");
                }
                for (key, description) in &call.options {
                    println!("  {key} = {}\n    {description}", call.settings[key]);
                }
                println!(
                    "\nPIPELINE\n  {}",
                    guide
                        .calls
                        .iter()
                        .map(|s| s.name.as_str())
                        .collect::<Vec<_>>()
                        .join(" -> ")
                );
                println!("\nOUTPUT\n  {}\n\nEXAMPLE", guide.output);
                if guide.id == "referrals" {
                    println!("  Open /automation?pipeline=referrals in the Dashboard.");
                } else {
                    println!("  bash gds/Doctrine/workbench.sh run {}", guide.id);
                }
            }
        }
        _ => {
            return Err("Usage: shell_components [--list | --man NAME | --check | --record]".into())
        }
    }
    Ok(())
}

fn modes(c: ShellComponent) -> String {
    c.modes()
        .iter()
        .map(|m| m.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}
