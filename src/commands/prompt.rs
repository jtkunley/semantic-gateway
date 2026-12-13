//! Interactive hierarchical command prompt.

use rustyline::error::ReadlineError;
use rustyline::DefaultEditor;
use tracing::{error, info};

use crate::customers::LoadedCustomer;
use crate::domain::CustomerId;
use crate::services::{self, Session};

use super::tree::{self, display_path, format_help, Command, NavPath};

pub fn run(mut loaded: LoadedCustomer) -> Result<(), Box<dyn std::error::Error>> {
    let handle = loaded.handle.clone();
    let setup = loaded.setup.clone();
    let path = loaded.path.clone();

    let mut rl = DefaultEditor::new()?;
    let mut nav: NavPath = Vec::new();

    println!("Semantic Gateway — Foundation prompt");
    println!("Customer `{handle}` ({setup}) from {}.", path.display());
    println!("Type 'help' for commands, 'quit' to exit.\n");
    info!(
        event = "prompt.start",
        customer = %handle,
        setup = %setup,
        "interactive prompt started"
    );

    loop {
        let prompt = format!("{handle}{}> ", display_path(&nav));
        match rl.readline(&prompt) {
            Ok(line) => {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                let _ = rl.add_history_entry(line);
                if handle_line(&mut loaded, &handle, &mut nav, line)? {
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
        customer = %handle,
        customers = loaded.state.customer_count(),
        "interactive prompt exited"
    );
    Ok(())
}

/// Returns `true` when the session should end.
fn handle_line(
    loaded: &mut LoadedCustomer,
    handle: &str,
    path: &mut NavPath,
    line: &str,
) -> Result<bool, Box<dyn std::error::Error>> {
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

    // Prefer leaf match on the first token so `update email …` keeps trailing args.
    let first = tokens[0];
    match tree::resolve(path, &[first]) {
        Ok((new_path, Some(command))) => {
            *path = parent_of(&new_path);
            let args = &tokens[1..];
            dispatch_command(loaded, handle, command, args);
        }
        Ok((_new_path, None)) => {
            // Group navigation may use multiple tokens (e.g. support dispute).
            match tree::resolve(path, &tokens) {
                Ok((full_path, Some(command))) => {
                    *path = parent_of(&full_path);
                    dispatch_command(loaded, handle, command, &[]);
                }
                Ok((full_path, None)) => {
                    *path = full_path;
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
        }
        Err(_) => match tree::resolve(path, &tokens) {
            Ok((new_path, Some(command))) => {
                *path = parent_of(&new_path);
                dispatch_command(loaded, handle, command, &[]);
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
        },
    }

    Ok(false)
}

fn dispatch_command(loaded: &mut LoadedCustomer, handle: &str, command: Command, args: &[&str]) {
    let mut session = Session::new(CustomerId::new(handle), &mut loaded.state);
    let outcome = services::dispatch(&mut session, command, args);
    services::print_outcome(&outcome);
}

fn parent_of(path: &[String]) -> NavPath {
    if path.is_empty() {
        Vec::new()
    } else {
        path[..path.len() - 1].to_vec()
    }
}
