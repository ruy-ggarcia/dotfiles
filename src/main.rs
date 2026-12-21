mod assets;
mod engine;
mod font;
mod models;
mod scanner;
mod symlink;
mod template;
mod tui;

use std::path::Path;

use inquire::InquireError;
use models::{Font, Shell, TerminalEmulator, UserSelection};
use scanner::{scan_installed_themes, scan_shells, scan_terminal_emulators, seed_default_themes};

fn main() {
    if std::env::args().any(|a| a == "--help" || a == "-h") {
        println!("dotfiles — configure your terminal environment\n");
        println!("USAGE:");
        println!("    dotfiles\n");
        println!("OPTIONS:");
        println!("    -h, --help    Print this help message and exit");
        return;
    }

    if let Err(e) = run() {
        match e.downcast_ref::<InquireError>() {
            Some(InquireError::OperationCanceled) | Some(InquireError::OperationInterrupted) => {
                print!("\r\x1b[2K");
                println!("Setup canceled by user.");
                std::process::exit(0)
            }
            _ => {
                eprintln!("Error: {e}");
                std::process::exit(1);
            }
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let entries = [
        (Shell::Bash, Path::new("/bin/bash")),
        (Shell::Bash, Path::new("/usr/bin/bash")),
        (Shell::Zsh, Path::new("/bin/zsh")),
        (Shell::Zsh, Path::new("/usr/bin/zsh")),
    ];

    let detected_shells = scan_shells(&entries);

    let terminal_emulator_entries = [
        (TerminalEmulator::Kitty, Path::new("/usr/local/bin/kitty")),
        (TerminalEmulator::Kitty, Path::new("/usr/bin/kitty")),
        (
            TerminalEmulator::Kitty,
            Path::new("/Applications/kitty.app/Contents/MacOS/kitty"),
        ),
        (
            TerminalEmulator::Alacritty,
            Path::new("/usr/local/bin/alacritty"),
        ),
        (TerminalEmulator::Alacritty, Path::new("/usr/bin/alacritty")),
        (
            TerminalEmulator::Alacritty,
            Path::new("/Applications/Alacritty.app/Contents/MacOS/alacritty"),
        ),
        (
            TerminalEmulator::Ghostty,
            Path::new("/usr/local/bin/ghostty"),
        ),
        (TerminalEmulator::Ghostty, Path::new("/usr/bin/ghostty")),
        (
            TerminalEmulator::Ghostty,
            Path::new("/Applications/Ghostty.app/Contents/MacOS/ghostty"),
        ),
    ];
    let detected_terminal_emulators = scan_terminal_emulators(&terminal_emulator_entries);

    let home = std::env::var("HOME").unwrap_or_default();
    let font_dirs = font::font_dirs(&home);
    let font_dir_refs: Vec<&std::path::Path> = font_dirs.iter().map(|p| p.as_path()).collect();
    let detected_fonts = font::scan_fonts(&font_dir_refs);

    let themes_base = std::path::PathBuf::from(&home).join(".config/dotfiles/themes");
    seed_default_themes(&themes_base)?;
    let themes = scan_installed_themes(&themes_base);

    let selection = UserSelection {
        shells: tui::select_shells(detected_shells)?,
        terminal_emulators: tui::select_terminal_emulators(detected_terminal_emulators)?,
        font: Font {
            family: tui::select_font(detected_fonts)?,
            size: tui::select_font_size()?,
        },
        theme: tui::select_theme(themes)?,
    };

    let plan = engine::generate_plan(selection);
    engine::print_summary(&plan);

    let output_dir = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default())
        .join(".config/dotfiles/rendered");
    std::fs::create_dir_all(&output_dir).ok();
    engine::execute_plan(&plan, &output_dir);

    Ok(())
}
