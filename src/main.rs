mod nixos;
mod devshells;
pub mod utils;

use enum_display::EnumDisplay;
use inquire_derive::Selectable;

fn main() {
    if let Ok(mo) = MainOptions::select("What do you want to do?").prompt() {
        match mo {
            MainOptions::Nixos => nixos::select(),
            MainOptions::Devshells => devshells::select(),
        }
    } else {
        utils::error_out("Unable to parse selection");
    }
}

#[derive(Selectable, EnumDisplay, Debug, Copy, Clone)]
enum MainOptions {
    Nixos,
    Devshells,
}
