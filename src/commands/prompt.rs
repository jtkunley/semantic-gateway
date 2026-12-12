//! Interactive hierarchical command prompt.

use rustyline::error::ReadlineError;
use rustyline::DefaultEditor;
use tracing::{error, info};

use crate::scenarios::LoadedScenario;
use crate::services;
use crate::store::SimulationState;

use super::tree::{self, display_path, format_help, NavPath};

pub fn run(loaded: LoadedScenario) -> Result<(), Box<dyn std::error::Error>> {
    let LoadedScenario {
        id: scenario_id,
        description,
        path,
        state,
    } = loaded;
    // Held for upcoming service wiring (handlers still log-only).
    let state: SimulationState = state;
    let customer_count = state.customer_count();

    let mut rl = DefaultEditor::new()?;
    let mut nav: NavPath = Vec::new();

    println!("Semantic Gateway — Foundation prompt");
    println!(
        "Scenario {scenario_id} loaded from {} ({customer_count} customer(s)).",
        path.display()
    );
    if let Some(description) = description.as_deref() {
        println!("{description}");
    }
    println!("Type 'help' for commands, 'quit' to exit.\n");
    info!(
        event = "prompt.start",
        scenario_id = %scenario_id,
        customers = customer_count,
        "interactive prompt started"
    );

    loop {
        let prompt = format!("sg{}> ", display_path(&nav));
        match rl.readline(&prompt) {
            Ok(line) => {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                let _ = rl.add_history_entry(line);
                if handle_line(&mut nav, line)? {
                    break;
                }
            }
            Err(ReadlineError::Interrupted) => {
                println!("^C");
                continue;
            }
            Err(ReadlineError::Eof) => {
                println!();
                break;
            }
            Err(err) => {
                error!(?err, "readline error");
                return Err(err.into());
            }
        }
    }

    info!(
        event = "prompt.exit",
        customers = state.customer_count(),
        "interactive prompt exited"
    );
    Ok(())
}

/// Returns `true` when the session should end.
fn handle_line(path: &mut NavPath, line: &str) -> Result<bool, Box<dyn std::error::Error>> {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    if tokens.is_empty() {
        return Ok(false);
    }

    match tokens[0] {
        "quit" | "exit" | "q" => {
            info!(command = "quit", "handler invoked");
            return Ok(true);
        }
        "help" | "?" => {
            info!(command = "help", path = %display_path(path), "handler invoked");
            println!("{}", format_help(path));
            return Ok(false);
        }
        "back" | ".." => {
            info!(command = "back", "handler invoked");
            path.pop();
            return Ok(false);
        }
        "/" | "root" => {
            info!(command = "root", "handler invoked");
            path.clear();
            return Ok(false);
        }
        _ => {}
    }

    match tree::resolve(path, &tokens) {
        Ok((new_path, Some(command))) => {
            *path = parent_of(&new_path);
            services::dispatch(command);
        }
        Ok((new_path, None)) => {
            *path = new_path;
            if let Ok(node) = tree::node_at(path) {
                if node.leaf.is_none() && !node.children.is_empty() {
                    println!("{}", format_help(path));
                }
            }
        }
        Err(err) => {
            eprintln!("error: {err}");
            eprintln!("Try 'help' for commands at {}.", display_path(path));
        }
    }

    Ok(false)
}

fn parent_of(path: &[String]) -> NavPath {
    if path.is_empty() {
        Vec::new()
    } else {
        path[..path.len() - 1].to_vec()
    }
}
