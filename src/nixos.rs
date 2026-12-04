use crate::utils::{self, error_out};
use enum_display::EnumDisplay;
use inquire_derive::Selectable;
use std::{env, path, process::Command};

pub fn select() {
    if let Ok(nixos_opt) = NixosOptions::select("What do you want to do?").prompt() {
        match nixos_opt {
            NixosOptions::Rebuild => rebuild(),
            NixosOptions::Clean => clean(),
        }
    } else {
        error_out("Unable to parse selection");
    }
}

fn rebuild() {
    let mut nixos_dir = env::var("NHH_NIXOS_DIR").unwrap_or_else(|_| {
        eprintln!("NHH_NIXOS_DIR is not set!\nUsing /etc/nixos");
        String::from("/etc/nixos")
    });
    nixos_dir = utils::expand_tilde(nixos_dir);
    if let Err(e) = env::set_current_dir(path::Path::new(&nixos_dir)) {
        error_out(format!("Unable to set directory to NHH_NIXOS_DIR, {e}"));
    }
    if let Ok(c) = RebuildOptions::select("How do you want to rebuild?").prompt() {
        let prefs = RebuildPreferences::all();
        if let Ok(prefs) = inquire::MultiSelect::new("Choose preferences for rebuild", prefs)
            .with_default(&[0, 1, 2])
            .prompt()
        {
            let mut command = Command::new("nh");
            let mut args = Vec::from(["os"]);
            match c {
                RebuildOptions::Update => args.append(&mut vec!["switch", "--update"]),
                RebuildOptions::Switch => args.push("switch"),
                RebuildOptions::Boot => args.push("boot"),
                RebuildOptions::Test => args.push("test"),
            }
            args.push("--ask");
            if prefs.contains(&RebuildPreferences::Format) {
                if let Ok(c) = Command::new("alejandra").arg(".").spawn() {
                    if let Err(e) = c.wait_with_output() {
                        error_out(format!("Unable to format with alejandra, {e}"));
                    }
                } else {
                    error_out("Unable to format with alejandra");
                }
            }
            let mut gs = Command::new("git");
            gs.args(["stage", "."]);
            if prefs.contains(&RebuildPreferences::GitStageFirst) {
                if let Ok(c) = gs.spawn() {
                    if let Err(e) = c.wait_with_output() {
                        error_out(format!("Unable to stage files with git, {e}"));
                    }
                } else {
                    error_out("Unable to stage files with git");
                }
            }
            let host;
            if prefs.contains(&RebuildPreferences::SpecifyHost) {
                args.push("-H");
                if let Ok(temp) = inquire::Text::new("Which host do you want to use?").prompt() {
                    host = temp.trim().to_string();
                    args.push(&host);
                }
            }
            if let Ok(c) = command.args(args).spawn() {
                if let Err(e) = c.wait_with_output() {
                    error_out(format!("Unable to rebuild with nh, {e}"));
                }
            } else {
                error_out("Unable to rebuild with nh");
            }
            if prefs.contains(&RebuildPreferences::GitCommitAfter) {
                if let Ok(c) = gs.spawn() {
                    if let Err(e) = c.wait_with_output() {
                        error_out(format!("Unable to stage files with git, {e}"));
                    }
                } else {
                    error_out("Unable to stage files with git");
                }
                if let Ok(c) = Command::new("git").arg("commit").spawn() {
                    if let Err(e) = c.wait_with_output() {
                        error_out(format!("Unable to commit with git, {e}"));
                    }
                } else {
                    error_out("Unable to commit with git");
                }
            }
        } else {
            error_out("Unable to parse selection");
        }
    } else {
        error_out("Unable to parse selection");
    }
}

fn clean() {
    let options = CleaningPreferences::all();
    if let Ok(selected) = inquire::MultiSelect::new("Select your preferences:", options)
        .with_default(&[0, 1])
        .prompt()
    {
        let mut args = vec!["clean", "all", "--ask", "--no-direnv"];
        let mut optimize = false;
        let mut boot = false;
        for i in selected {
            match i {
                CleaningPreferences::Optimize => optimize = true,
                CleaningPreferences::RebuildBoot => boot = true,
                CleaningPreferences::CleanDirenv => _ = args.pop(),
            }
        }
        if let Ok(c) = Command::new("nh").args(args).spawn() {
            if let Err(e) = c.wait_with_output() {
                error_out(format!("Unable to run nh clean, {e}"));
            }
        } else {
            error_out("Unable to run nh clean");
        }
        if boot {
            if let Ok(c) = Command::new("nh").args(["os", "boot", "--ask"]).spawn() {
                if let Err(e) = c.wait_with_output() {
                    error_out(format!("Unable to rebuild boot with nh, {e}"));
                }
            } else {
                error_out("Unable to rebuild boot with nh");
            }
        }
        if optimize && let Ok(c) = Command::new("nix").args(["store", "optimise"]).spawn() {
            if let Err(e) = c.wait_with_output() {
                error_out(format!("Unable to run nix store optimise, {e}"));
            } else {
                println!("Optimized!");
            }
        } else if optimize {
            error_out("Unable to run nix store optimize");
        }
    } else {
        error_out("Unable to parse selection");
    }
}

#[derive(Selectable, EnumDisplay, Debug, Copy, Clone)]
enum NixosOptions {
    Rebuild,
    Clean,
}

#[derive(Selectable, EnumDisplay, Debug, Copy, Clone)]
enum RebuildOptions {
    Update,
    Switch,
    Boot,
    Test,
}

#[derive(Selectable, EnumDisplay, Debug, Copy, Clone, PartialEq)]
enum RebuildPreferences {
    GitStageFirst,
    GitCommitAfter,
    Format,
    SpecifyHost,
}
impl RebuildPreferences {
    fn all() -> Vec<Self> {
        vec![
            RebuildPreferences::Format,
            RebuildPreferences::GitStageFirst,
            RebuildPreferences::GitCommitAfter,
            RebuildPreferences::SpecifyHost,
        ]
    }
}

#[derive(Selectable, EnumDisplay, Debug, Copy, Clone)]
enum CleaningPreferences {
    Optimize,
    RebuildBoot,
    CleanDirenv,
}
impl CleaningPreferences {
    fn all() -> Vec<Self> {
        vec![
            CleaningPreferences::Optimize,
            CleaningPreferences::RebuildBoot,
            CleaningPreferences::CleanDirenv,
        ]
    }
}
