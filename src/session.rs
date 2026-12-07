//! Who ends a session: the person, never the run (Phase 20). [CLAUDE]
//!
//! A run from the menu, or in a console window the program opened itself
//! (started from Explorer, a folder dropped on it), is held: when it is
//! done, the closing bar waits under what it printed — enter goes back to
//! the menu, q quits. A run from a shell ends as a command does, the
//! shell's prompt under it, so scripts and pipes are as they were.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

/// The session is held open (`hold`).
static HELD: AtomicBool = AtomicBool::new(false);
/// What a run's own last bar chose (`choose`): 0 nothing, 1 the menu,
/// 2 quit.
static CHOSEN: AtomicU8 = AtomicU8::new(0);

/// How a held run ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    Menu,
    Quit,
}

/// Hold the session: the run's end waits for the person.
pub fn hold() {
    HELD.store(true, Ordering::SeqCst);
}

pub fn held() -> bool {
    HELD.load(Ordering::SeqCst)
}

/// A run's own last bar (batch's: open, undo) took the menu-or-quit
/// choice; the closing bar is not asked again.
pub fn choose(end: End) {
    CHOSEN.store(
        match end {
            End::Menu => 1,
            End::Quit => 2,
        },
        Ordering::SeqCst,
    );
}

/// The choice a run made, cleared for the next run.
pub fn take_chosen() -> Option<End> {
    match CHOSEN.swap(0, Ordering::SeqCst) {
        1 => Some(End::Menu),
        2 => Some(End::Quit),
        _ => None,
    }
}

/// The console window is this program's alone: Windows closes it the
/// moment the program ends (an Explorer double-click, a folder dropped on
/// the program). Elsewhere a terminal outlives what runs in it.
#[cfg(windows)]
pub fn owns_console() -> bool {
    use windows::Win32::System::Console::GetConsoleProcessList;
    let mut ids = [0u32; 4];
    // SAFETY: the buffer is ours and its length is passed with it
    let n = unsafe { GetConsoleProcessList(&mut ids) };
    n == 1
}

#[cfg(not(windows))]
pub fn owns_console() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_is_taken_once() {
        assert_eq!(take_chosen(), None);
        choose(End::Quit);
        assert_eq!(take_chosen(), Some(End::Quit));
        assert_eq!(take_chosen(), None);
        choose(End::Menu);
        assert_eq!(take_chosen(), Some(End::Menu));
    }
}
