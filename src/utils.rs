use std::{env, fs, path};

pub fn error_out<E: std::fmt::Display>(e: E) {
    eprintln!("Error: {e}");
    std::process::exit(1);
}

pub fn expand_tilde(mut dir: String) -> String {
    if dir.starts_with('~') {
        dir.remove(0);
        let user = env::var("USER").unwrap();
        return String::from("/home/") + &user + &dir;
    }
    dir
}

pub fn list_dir(path: &path::Path) -> Vec<String> {
    let mut paths: Vec<String> = Vec::new();
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries {
            match entry {
                Ok(entry) => {
                    let buf = entry.path();
                    let path = buf.to_str();
                    match path {
                        Some(path) => {
                            paths.push(path.to_string());
                        }
                        None => {
                            eprintln!(
                                "Error: Unable to convert path to string\nMoving on to next..."
                            )
                        }
                    }
                }
                Err(e) => eprintln!("Error: {e}"),
            }
        }
    } else {
        error_out("Unable to read devshells directory");
    }
    paths
}
