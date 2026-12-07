//! The help page (docs/CLI.md §1). Commands first and lit; everything
//! else dimmer. Every line fits 80 cells.

use crate::render::Renderer;
use crate::theme::Role;
use crate::util::{fit, visible_width};

pub fn page(r: &Renderer) {
    let t = &r.theme;
    let g = t.glyphs;
    let p = |s: &str| t.paint(Role::Plate, s);
    let d = |s: &str| t.paint(Role::Dupe, s);
    let k = |s: &str| t.paint_bold(Role::Keep, s);
    let i = |s: &str| t.paint(Role::Info, s);

    let row = |lead: String, text: &str| format!(" {}{}", lead, d(text));
    let c = |cmd: &str, text: &str| row(k(&fit(cmd, 8)), text);
    let tok = |t_: &str, text: &str| row(i(&fit(t_, 8)), text);
    let fl = |short: &str, long: &str, text: &str| {
        row(format!("{} {}", p(&fit(short, 3)), p(&fit(long, 16))), text)
    };

    let lines = vec![
        {
            // the name on the brand's amber plate, as the menu and every
            // run carry it (Phase 20: the page had a plain name over a
            // rule), the build on the right
            let plate = if t.color {
                "\x1b[1;38;2;24;22;18;48;2;255;176;0m dedupe \x1b[0m".to_string()
            } else {
                t.paint_bold(Role::Plate, "dedupe")
            };
            let left = format!(" {plate}  {}", d("the deduplifier"));
            let id = crate::build_id();
            let gap = t
                .width
                .saturating_sub(1 + visible_width(&left) + visible_width(&id))
                .max(2);
            format!("{left}{}{}", " ".repeat(gap), t.paint(Role::Rule, &id))
        },
        String::new(),
        format!(
            " {} {} {} {} {} {}",
            p("dedupe"),
            k("<command>"),
            i("[PATH]"),
            i("[.]"),
            i("[img|vid]"),
            d("[flags]")
        ),
        String::new(),
        c(
            "batch",
            &format!(
                "the whole tree: copies and lookalikes into PATH{}_milked",
                std::path::MAIN_SEPARATOR
            ),
        ),
        c(
            "find",
            "list every duplicate group, then decide in the workspace",
        ),
        c(
            "milk",
            &format!(
                "move duplicates into PATH{}_milked",
                std::path::MAIN_SEPARATOR
            ),
        ),
        c(
            "purge",
            "verify bytes, then send duplicates to the Recycle Bin",
        ),
        c(
            "doctor",
            "check terminal, folder, volumes, bin, ffmpeg, HEIC, model",
        ),
        String::new(),
        tok("PATH", "root folder                         default: here"),
        tok(
            ".",
            "include subfolders                  default: this folder only",
        ),
        tok(
            "img",
            "images only (HEIC, AVIF, RAW too)   default: everything",
        ),
        tok("vid", "videos only (ffmpeg)"),
        String::new(),
        fl("-n", "--dry-run", "show what would change, change nothing"),
        fl(
            "-q",
            "--quick-search",
            "byte copies only, by size and 64 KiB samples; no near pass",
        ),
        fl(
            "",
            "--skip NAME",
            "leave out folders and files named NAME (* ?); remembered",
        ),
        fl(
            "",
            "--unskip NAME",
            "forget a skipped name; --unskip all forgets every one",
        ),
        fl(
            "",
            "--min SIZE",
            "leave out files under SIZE (100k, 2m), this run",
        ),
        fl(
            "-u",
            "--undo",
            "reverse the last milk or purge under PATH; pick if several",
        ),
        fl(
            "-v",
            "--verbose",
            "every stage, group and file, in place of one line a pass",
        ),
        fl("-dr", "--doctor", "same as the doctor command"),
        fl("-h", "--help", "this page"),
        fl(
            "-V",
            "--version",
            "the version and the commit it was built from",
        ),
        String::new(),
        row(
            p(&fit("dedupe", 8)),
            "with nothing after it opens the workflow menu",
        ),
        row(
            p(&fit("near", 8)),
            "resized, rotated, mirrored, re-encoded, boxed copies are found too",
        ),
        row(
            p(&fit("crops", 8)),
            "and heavy edits with the deep model; dedupe doctor installs it",
        ),
        row(
            p(&fit("keep", 8)),
            "a file not named or filed as a copy stays; then the oldest",
        ),
        row(
            p(&fit("ctrl-c", 8)),
            "during milk or purge stops after the file in hand; undo still works",
        ),
        row(
            p(&fit("journal", 8)),
            "written only when milk or purge changes something",
        ),
        String::new(),
        format!(
            " {} {}",
            d(g.bullet),
            d("find and dry runs never change the folder; purge never hard-deletes")
        ),
    ];
    for l in lines {
        println!("{l}");
    }
}
