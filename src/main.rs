use std::process::ExitCode;

use dedupe::actions;
use dedupe::cli::{self, Command};
use dedupe::doctor;
use dedupe::help;
use dedupe::menu;
use dedupe::render::Renderer;
use dedupe::session::{self, End};
use dedupe::theme::Theme;

fn main() -> ExitCode {
    // before any worker thread exists: the local-date offset for keep lines
    dedupe::util::init_local_offset();
    let theme = Theme::detect();
    let r = Renderer::new(theme);
    let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    let args: Vec<String> = std::env::args().skip(1).collect();
    // which build this is, alone on its line for scripts and logs
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("dedupe {}", dedupe::build_id());
        return ExitCode::SUCCESS;
    }

    // Ctrl-C ends a scan at once (with a clean newline after the in-place
    // progress line) and, once a change has started, stops it after the
    // file in hand with the journal written — see interrupt.rs
    dedupe::interrupt::install();
    // a console window this program opened closes with it: the run waits
    // for the person to quit (Phase 20)
    let own_window = !args.is_empty() && theme.live && session::owns_console();
    if own_window {
        session::hold();
    }
    let mut code = run(&args, &cwd, &r, theme);
    if own_window && closing(&r) == End::Menu {
        code = menu_loop(&cwd, &r, theme, code);
    }
    ExitCode::from(code as u8)
}

/// The menu, again and again: each run held, each ending at the closing
/// bar, until the person quits (Phase 20: a run from the menu used to end
/// the program, and with it the window Explorer had opened).
fn menu_loop(cwd: &std::path::Path, r: &Renderer, theme: Theme, mut code: i32) -> i32 {
    session::hold();
    loop {
        match menu::run(theme, &cwd.to_string_lossy()) {
            Ok(Some(menu_args)) => {
                code = run(&menu_args, cwd, r, theme);
                if closing(r) == End::Quit {
                    return code;
                }
            }
            Ok(None) => return code,
            Err(e) => {
                r.error(&format!("menu unavailable  {e}"));
                help::page(r);
                return actions::EXIT_USER;
            }
        }
    }
}

/// The closing bar under a held run: enter, the menu; q or esc, quit.
/// When the run's own last bar already asked (batch's), its answer.
fn closing(r: &Renderer) -> End {
    use dedupe::workspace::{pause, state::Key};
    if let Some(end) = session::take_chosen() {
        return end;
    }
    loop {
        match pause(r, &[("enter", "menu"), ("q", "quit")]) {
            Key::Enter => return End::Menu,
            Key::Char('q') | Key::Esc | Key::Quit => return End::Quit,
            _ => {}
        }
    }
}

fn run(args: &[String], cwd: &std::path::Path, r: &Renderer, theme: Theme) -> i32 {
    let mut inv = match cli::parse(args, cwd) {
        Ok(i) => i,
        Err(e) => {
            r.error(&e.to_string());
            return actions::EXIT_USER;
        }
    };
    // the fold, unless the full listing is asked for: `--verbose` this
    // time, or DEDUPE_VERBOSE=1 always
    let verbose = inv.verbose || std::env::var("DEDUPE_VERBOSE").is_ok_and(|v| v == "1");
    let mut folded = theme;
    folded.fold = !verbose;
    let renderer = Renderer::new(folded);
    let r = &renderer;
    // the skip list in force: remembered, plus --skip, minus --unskip
    if matches!(
        inv.command,
        Command::Batch | Command::Find | Command::Milk | Command::Purge | Command::Doctor
    ) {
        inv.skip = dedupe::skip::resolve(&inv.skip_add, &inv.skip_remove);
    }

    match inv.command {
        Command::Help => {
            help::page(r);
            actions::EXIT_OK
        }
        Command::Menu => {
            if !theme.live {
                // nothing to steer with; show the page instead
                help::page(r);
                return actions::EXIT_OK;
            }
            menu_loop(cwd, r, theme, actions::EXIT_OK)
        }
        Command::Doctor => doctor::page(&inv, r),
        _ => actions::run(&inv, r),
    }
}
