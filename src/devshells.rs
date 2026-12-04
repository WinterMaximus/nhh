use crate::utils::{self, error_out};
use enum_display::EnumDisplay;
use inquire_derive::Selectable;
use std::{env, process::Command};

pub fn select() {
    if let Ok(dev_opt) = DevshellOptions::select("What do you want to do?").prompt() {
        match dev_opt {
            DevshellOptions::Init => init(),
            DevshellOptions::Update => upd(),
        }
    } else {
        error_out("Unable to parse selection");
    }
}

fn init() {
    if let Ok(mut script_dir_str) = env::var("NHH_DEVSHELLS_DIR") {
        script_dir_str = utils::expand_tilde(script_dir_str);
        let script_dir = std::path::Path::new(&script_dir_str);
        let entry_paths = utils::list_dir(script_dir);
        let mut entry_names = std::collections::HashMap::new();
        for i in entry_paths {
            let name = i
                .rsplit_terminator('/')
                .next()
                .unwrap()
                .split('.')
                .next()
                .unwrap();
            entry_names.insert(name.to_string(), i);
        }
        let choice = inquire::Select::new(
            "Choose template to clone:",
            Vec::from_iter(entry_names.keys()),
        )
        .prompt();
        if let Ok(choice) = choice {
            if let Err(e) = Command::new("sh")
                .args(["-c", entry_names.get(choice).unwrap()])
                .output()
            {
                error_out(format!("Unable to run initilization script, {e}"));
            }
            println!("Devshell initialized!");
        } else {
            error_out("Unable to parse choice");
        }
    } else {
        error_out(
            "NHH_DEVSHELL_DIR not set\n
                Set this to the directory with your devshell initialization scripts",
        );
    }
}

fn upd() {
    if let Ok(c) = Command::new("nix").args(["flake", "update"]).spawn() {
        if let Err(e) = c.wait_with_output() {
            error_out(format!("Unable to update flake, {e}"));
        } else {
            println!("Flake updated!");
        }
    } else {
        error_out("Unable to update flake");
    }
}

#[derive(Selectable, EnumDisplay, Debug, Copy, Clone)]
enum DevshellOptions {
    Update,
    Init,
}
