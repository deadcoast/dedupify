# CLI — resolved grammar, output design, interactive workflows

**[SPEC]** = from the attached design. **[CLAUDE]** = my decision where the
design is silent or in conflict; each one is reversible.

---

## 1. Grammar

```txt
dedupe                                   interactive workflow menu
dedupe <command> [PATH] [.] [img|vid]    native command
       [--skip NAME]… [--unskip NAME|all]… [--min SIZE] [-v]
dedupe --undo | -u  [PATH]               reverse a change under PATH (several pending: choose)
dedupe doctor | --doctor | -dr [PATH]    troubleshooting suite
dedupe batch [PATH] [img|vid] [-n]       the whole tree, done for you (§2b)
dedupe --help | -h                       help page
dedupe --version | -V                    the version and the commit built from
```

Commands **[SPEC]**: `find`, `milk`, `purge`.

Positional tokens are order-independent after the command **[CLAUDE]**:

| token | meaning |
| --- | --- |
| `PATH` | root directory; default is the current directory |
| `.` | **all** — recurse into subdirectories **[SPEC]**. Absent ⇒ the root's own files only |
| `img` / `image` | images only **[SPEC]** |
| `vid` / `video` | videos only **[SPEC]** — one kind per run; both at once is an error, since leaving both out already means everything **[CLAUDE]** |

Conflict resolved **[CLAUDE]**: `.` is both "the current directory" and the
spec's "all" token. Rule: a lone `.` is always the **all** switch; the root is
`PATH` when given, else the current directory. So `dedupe find .` and
`dedupe find D:\pics .` both recurse, and `dedupe find` scans the current
directory without recursing. There is no way to pass `.` as a path, and none
is needed — omitting PATH already means the current directory.

Flags:

| long | short | effect |
| --- | --- | --- |
| `--help` | `-h` | **[SPEC]** proprietary help page; its first line carries the name on the brand's plate, as the menu and every run do (Phase 20), and the build on the right, `0.2.0 · 9720ec7` **[CLAUDE]** |
| `--version` | `-V` | **[CLAUDE, 0.2.0]** `dedupe 0.2.0 · 9720ec7`: the version and the commit the binary was built from (`build.rs`, `git rev-parse --short=7 HEAD`), `+` after it when `src`, `Cargo.toml`, `Cargo.lock` or `build.rs` differed from that commit; the version alone when built outside a clone. Anything else on the line is ignored. Capital `V`: `-v` is `--verbose` |
| `--doctor` | `-dr` | **[SPEC]** troubleshooting suite. `-dr` is two characters; POSIX would read it as `-d -r`. `dedupe` has no `-d` or `-r`, and the token is rewritten to `doctor` before parsing, so the spec's alias works literally **[CLAUDE]** |
| `--dry-run` | `-n` | **[SPEC]** flag; short form **[CLAUDE]**, the convention of `make -n`, `rsync -n`, `git clean -n` |
| `--quick-search` | `-q` | **[SPEC]** flag; short form **[CLAUDE]**. `-q` is free because `dedupe` has no quiet mode: output is designed, not silenced; piping to a non-terminal switches to plain text automatically |
| `--undo` | `-u` | **[SPEC]** flag; the spec's `-` alias is unusable (a lone `-` is the stdin convention and cannot carry a flag), so `-u` **[CLAUDE]** |
| `--verbose` | `-v` | **[owner, Phase 17]** the full output of §3 — a stage line per stage, every group and every file, the totals and policy lines, a line per file an action takes — in place of the fold (§3a), which is the default. `DEDUPE_VERBOSE=1` makes it the default for every run **[CLAUDE]** |
| `--skip NAME` | — | **[CLAUDE, Phase 10]** leave out every folder and file named NAME (`*` and `?` allowed: `*.tmp`, `Lightroom*`), and remember it: later runs, in any folder, leave it out too. The list lives in the app folder beside the journals, never in the tree; every run that skips names it on its header line and counts what it left out on the SCAN line. Case is ignored on Windows, as the file system does. A folder is passed over whole |
| `--unskip NAME` / `--unskip all` | — | **[CLAUDE, Phase 10]** forget one name, or every one |
| `--min SIZE` | — | **[CLAUDE, Phase 10]** files under SIZE are not candidates, for this run only: `100k`, `2.5m`, `1g` or bytes, in the 1024-based units sizes are printed in. The header names the floor, the SCAN line counts what was under it, and the `next` lines and the menu's `again` carry it |

Value flags take the next token or `--flag=value`. A value flag with no
value, or a size that is not one, is a usage error (exit 1).

`find --dry-run` is accepted and identical to `find`: `find` never changes
the folder. `--undo` may follow any command (`dedupe milk --undo` **[SPEC]**)
and ignores the command: the journal, not the command, says what to reverse.

Ctrl-C **[CLAUDE]**: before a change starts it ends the run as in any
program (exit 130). Once `milk`, `purge` or `--undo` is moving files, the
first Ctrl-C lets the file in hand finish, stops, writes the journal for
what was done and prints the undo line; a second Ctrl-C ends the process
at once. While a change runs, the journal on disk is brought up to date
every 250 ms by an atomic replace, so a hard kill loses at most that
window. An interrupted `--undo` leaves the journal pending with the
entries still to restore, and the next `--undo` continues it.

Exit codes **[CLAUDE]**: 0 success, 1 user error (bad token, unreadable
root), 2 operational failure (a move or trash call failed; the journal holds
what did complete), 130 interrupted by Ctrl-C (the journal holds what did
complete).

---

## 2. Commands

### find **[SPEC]**

Runs the full suite — the exact pipeline (size → sample → full hash), the
near-duplicate image pass (DECODE → MATCH, NEAR groups) and the video
pass (FRAMES → MATCH, VIDEO groups; needs `ffmpeg` and `ffprobe`, on
PATH or where an installer put them, §2 doctor) — prints every group, and then **stays on the result**: on a
terminal a one-line bar offers the decisions a person makes at that point
(§2a); piped, it prints the `next` lines instead, the exact `milk` and
`purge` invocations for this root. `img` / `vid` scope what is scanned
and nothing else; `--quick-search` is the fast byte-copy tier and skips
the near passes, ending with a `full` line that names the full run.
(Phase 8. Before it, `find` ran the near passes only with a kind token,
so `find . img` could list fifteen near duplicates and `milk .` answer
"no duplicates"; one rule for depth removed that.)

**Formats** (Phase 10, RESEARCH §2.9–2.10) **[CLAUDE]**. Every image
extension the scan accepts has a decoder (`decode.rs`), chosen by the
file's bytes:

- JPEG, PNG, GIF, WebP, BMP, TIFF, ICO: the `image` crate, EXIF
  orientation applied;
- HEIC, HEIF, AVIF (`.heic .heif .hif .avif`): the container is read
  here and its tiles decoded by ffmpeg as an elementary stream, so any
  ffmpeg with HEVC (and libdav1d or libaom for AVIF) works, including
  versions before 8.1 that cannot compose a phone's tiled photo
  themselves; the container's crop, rotation and mirror are applied, and
  the capture moment comes from its Exif item;
- camera RAWs (`.cr2 .cr3 .crw .nef .nrw .arw .sr2 .srf .dng .raf .orf
  .rw2 .rwl .pef .srw .x3f .3fr .fff .iiq .erf .kdc .dcr .mrw .mos`): the
  camera's embedded JPEG preview, oriented by the RAW's metadata; a RAW
  with no preview goes to ffmpeg;
- anything else ffmpeg reads (JPEG XL, PSD): its first frame.

The DECODE line names the routes it used (`12 HEIC   3 RAW   1 AVIF`)
and what it could not decode, by the reason a person can act on (`2 need
ffmpeg`, `1 RAW without a preview`, `1 undecodable`).

**RAW in a group.** A RAW is the keeper of its group (after the
shared-moment rule). Its size column reads `RAW`: the size of a RAW's
picture is not read, only its preview's, so no size is compared with it
and an export of it is described `from the RAW`. As a member (another RAW
of the shot, or after `k` made a JPEG the keeper) it is `raw`: listed,
never moved or binned, not even by hand. The camera's own JPEG of it —
same folder, same name — is `pair  RAW + JPEG`: `milk` and `purge` leave
it with its RAW (`kept~`, counted on its own footer line), the workspace
offers it by hand. A byte copy of a RAW is an exact duplicate as always.

```txt
 NEAR 002   1 similar  +1 pair   14.7 KB reclaimable
   keep  dcim/IMG_0041.CR2      RAW          1.12 MB  2020-09-13
   pair  dcim/IMG_0041.JPG      1200×800     84.2 KB  RAW + JPEG
   near  web/holiday.jpg        600×400      14.7 KB  from the RAW
```

### 2a. The result is the workspace **[CLAUDE, under FUOE]**

On a terminal, after `find` folds its passes and its yield (§3a), the
same groups open in a screen of their own (the alternate screen; what
`find` printed stays in the scrollback underneath). Phase 8 put a
one-line bar under the listing; Phase 9 made it a screen; Phase 17 drew
it in the fold **[CLAUDE; the owner's direction of 2026-11-13: the whole
output redesigned, long lists of one kind folded to a line]**:

```txt
 [dedupe] find  C:\Photos   recursive · images

╭─ GROUPS  12 ────────── s as listed ─ / filter ─╮ ╭─ shot_a.jpg ─────────────────────────────────────────────────────╮
│ COPIES    2 groups · 339 KB · 2 chosen  ───────│ │                                                                  │
│ ■ starr…ht.jpg  +1     301 KB  in exports      │ │      (the keeper in quadrant          (the file under the        │
│ ■ home.jpg      +1    37.1 KB  in exports      │ │       blocks, 24-bit colour)    ≈      cursor, the same)         │
│ SIMILAR   10 groups · 2.69 MB · 11 chosen  ────│ │                                                                  │
│ ■ graf1.png     +1     961 KB  mirrored        │ │ keep                              near                           │
│ ■ shot_a.jpg    +4     935 KB  same picture 2  │ │ shot_a.jpg                        shot_a_export.jpg              │
│▸  ├ keep  shot_a.jpg                     536 KB│ │ photos                            exports                        │
│ ■ ├ near  exports/shot_a_export.jpg      229 KB│ │ 1282×1110                         961×832                        │
│ ■ ├ near  aloeL.jpg                      313 KB│ │ 536 KB                            229 KB                         │
│ · ├ kin   shot_b.jpg                     647 KB│ │ 2026-11-14                        2026-11-14                     │
│ ■ └ near  exports/shot_a_stripped.jpg    392 KB│ │                                                                  │
│ ■ rubbe…e1.png  +1     358 KB  re-encoded      │ │ resized 75%                                                      │
│ □ right01.jpg   +2        0 B  unconfirmed 2   │ │                                                                  │
│                                                │ │ dHash   ━━━━━━━━━━━━━┃━━━━━━━━━━━━━━━━━━━━━━━━     0  ≤ 10    ✔  │
│                                                │ │ pHash   ━━━━━━━━━━━━━┃━━━━━━━━━━━━━━━━━━━━━━━━     0  ≤ 14    ✔  │
│                                                │ │ PDQ     ━━━━━━━━━━━━━┃━━━━━━━━━━━━━━━━━━━━━━━━     2  ≤ 31    ✔  │
╰────────────────────────────────────────────────╯ ╰───────────────────────── v view ─ f keep this folder ─ o reveal ─╯
 ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄
 13 selected  3.03 MB of 3.03 MB                                   [m] milk → _milked   [p] purge → Recycle Bin   [?] keys
```

**Keys where they act** **[CLAUDE; the owner's direction of 2026-11-14:
thirteen keys spelled out under the screen is not a design]**. No line of
the screen lists keys. A key is shown where what it acts on is, and only
while it does something there; every key is on the card `?` opens:

- the groups' frame carries, on its top edge, the order and the filter,
  each after the key that changes it: `s as listed`, `/ filter` (the
  filter's text once there is one);
- the comparison's frame carries, on its bottom edge, the keys for the
  file under the cursor, most used first: `v view` (when there is a
  pair), `k keep this` (on a file that is not the keeper), `f keep this
  folder` (`f any folder` when its folder is the preferred one), `c
  other shots` (on a group that has them), `o reveal`; what the edge has
  no room for is left off from the right;
- the bottom line: on the left what is chosen of what there is (shorter
  forms as the width needs: `13 selected  3.03 MB`, then `13 selected`),
  `2 by hand`, `keeping in exports`, and what a key just said; on the
  right the keys that act on the selection as keycaps — the key bold in
  amber on a chip a shade above the ground (`[m]` without colour) —
  `m milk → _milked`, `p purge → Recycle Bin` (or `space select` with
  nothing chosen), and `? keys`, which is never dropped: the keys before
  it go first;
- in a mode the bottom line is the mode's: `milk 13 → _milked · 3.03 MB`
  with `enter go` `esc back`; `/ cas_  1 of 12 groups` with `enter keep`
  `esc back`; `go to group 4_  1–12`.

**The key card** (`?`): a framed card over the middle of the screen,
the screen under it faded three quarters of the way to the ground; the
title line and the bottom line stay as they are. Four kinds — MOVE,
CHOOSE, LOOK, ACT — in two columns (one where the screen is narrower
than the card), each key a keycap set right against its words, the
kind's name over the words. Where the card would not fit, the words take
their short forms (`keep its folder` for `keep the copies in its
folder`). `?` or esc takes it away (esc then no longer leaves); the
other keys act under it.

From 100 columns (and 18 rows) the body is two framed panels, the
frames' rounded corners and edges in the groove; nothing — the cursor's
ground included — runs past a frame. Narrower, the groups alone fill the
width (the same lines, a file's line the full output's own).

**The groups**, left (42% of the width, 48–72 columns), titled `GROUPS`
and how many there are (`4 of 12` under a filter):

- **Sections**, one per kind, in the order `find` lists them: `COPIES`,
  `SIMILAR`, `VIDEO`, each in its kind's colour (§3a's hues) with its
  groups, what they free and how many files are chosen. When every
  group fits every section is open, a hairline after its figures; when
  they do not, the sections the cursor is not in fold to their one line,
  the hairline replaced by a skyline of their groups. Sorted by `s`, the
  sections give way to one, `GROUPS`, naming the order.
- **Groups**, one line each: the keeper's name, how many files beside
  it, what the group frees, a bar of that against the largest group
  shown (a slim rule to the half cell in the kind's colour, in its
  track), then what its files
  are — the members' words without their figures, most common first
  (§3a's tally); for copies, where they are: `in exports`, `beside it`.
- **The cursor's group** unfolds under its line on a tree (`├`, `└` in
  the kind's colour): each file's role in a word, its path, its size.
  Moving off the group folds it and unfolds the next.
- **The cursor's line** is lit across the panel on a ground of its
  kind's colour; its pointer `▸` breathes between amber and white
  between keys (its line drawn again twelve times a second).

**The comparison**, right, titled with the keeper's name in the kind's
colour, its frame tinted with it, the keys for its file on its bottom
edge:

- **The two pictures**, the keeper and the file under the cursor (the
  group's first other file when the cursor is on the group or its
  keeper), side by side, `=` between copies and `≈` between similar
  files. Where the terminal draws pictures (sixel, kitty or iTerm2
  graphics, below) each is drawn sharp, in the terminal's own pixels, at
  its own proportions in the cells the panel gives it, sized to the
  terminal's cell **[CLAUDE, Phase 19]**; `b` draws them in quadrant
  blocks instead, and `b` again sharp. Quadrant blocks — four pixels a
  cell, two across and two down, each cell in the two of its colours that
  fit its four best (of the seven ways to split four pixels in two, the
  one closest to its own means), 24-bit, on cells twice as tall as wide —
  are what every other terminal with colour shows, and there `b` is not
  on the key card. `v` shows the two at full size. They are decoded (and
  a sharp one encoded) by two workers off the key loop, the newest asked
  first (eight waiting at most) and each kept for the sitting; while one
  is coming a sheen runs across its place; a picture in blocks rises out
  of the panel's ground over 0.22 s when it arrives, a sharp one is
  there at once. A video shows its frame a third of the way in; a file
  that does not decode says `no picture`.
- **Under each picture**, in columns under it: its role; its name; its
  folder (the top folder by its own name); its pixels (as the scan read
  them, or as the picture decoded — the byte-for-byte pass reads none);
  its size; its date. What differs between the two is lit on the file's
  side in the kind's colour; what is the same is dim on both.
- **What the file is**, in its words (`resized 75%`; `every byte the
  same` for a copy), in the kind's colour.
- **Its evidence**, a gauge each: dHash, pHash and PDQ distances against
  their limits (≤ 10, ≤ 14, ≤ 31), the fit and the descriptor when
  measured (≥ 0.92, ≥ 0.70); for a video the frames' median distances
  and TMK's two levels (≥ 0.5, ≥ 0.8). A gauge is full when the two are
  the same — a distance empties toward half again its limit, a score
  fills to its value — with a mark where the limit falls; green within
  it with `✔`, red past it with `✖`; PDQ on a flat picture is drawn dim,
  `flat picture: not weighed`. A byte-for-byte copy has none: its
  evidence is every byte.
- The comparison sits in the middle of its frame.

**The gauge** under the panels (the line the full output drew as a
rule): the bytes chosen, of all the groups shown can free, in each
kind's colour on the groove.

Motion: when the cursor's group changes, its files come in from the
groove over four frames (30 ms apart); when the cursor crosses into
another kind, that section's groups do; when the selection changes the
gauge rolls to it over the same frames. A key pressed during the frames
ends them at once and is taken.

| mark | meaning |
| --- | --- |
| `■` | will be acted on |
| `□` | could be, is not: deselected, or grouped and not confirmed (off until chosen) |
| `◧` | a group with some of its members chosen |
| `·` | another shot — another capture moment, or another frame of the same second: never acted on by the program; `c` chooses a group's other shots by hand |
| `·` | a camera RAW under another keeper: never acted on, not even by hand |
| (none) | the keeper |

By default the selection is exactly what `milk` and `purge` act on from
the command line. A person may add an unconfirmed member (`similar,
unconfirmed`, `looks alike`) by hand: the bottom line counts it (`2 by
hand`), its action line says `by hand`, and the action's footer says
those were confirmed by a look, not by a second family of evidence. The
standing rule — two families before the program acts — is unchanged; a
person's look at the two files (`v`) is the second family for the files
they choose. A file listed in two groups (the keeper of an exact group
that stands for it in a near group, `+GROUP` on its line) counts once.

Culling a burst (Phase 11, NF-05) **[CLAUDE]**: the other shots of a
group (`kin`) are different photographs, so nothing the program does
takes one — not its rule, not `space` on the group's header, not `a`.
`c` on a group that has them chooses all of them at once, by hand
(`3 other shots chosen by you: different photographs, the keeper stays`);
`c` again, or `space` on one, lets them go. The keeper is the shot that
stays: `k` first to keep another. `c other shots` is on the
comparison's edge only on such a group, the confirm line counts them (`milk 4 → _milked, 2.05 MB,
3 by hand, 3 other shots`), and each prints `by hand` on its action
line. Which frame of a burst is the sharpest is left to the person's
look (`v`): a sharpness measure was tried against a burst pipeline's own
choice of frame and did no better than taking the first (VERIFICATION
§ Phase 11).

| key | what happens |
| --- | --- |
| `↑` `↓`, PgUp PgDn, Home End | move the cursor; the window scrolls, and a group's header comes into view with its first member |
| `space` | on a file: choose it or not; on a header: anything chosen → nothing, nothing chosen → the group's confirmed members (or, when it has none, the rest, by hand) |
| `a` | anything chosen → nothing; nothing chosen → the program's own choice |
| `k` | on a file: it becomes the group's keeper; the group is re-related to it (the geometric fit included where the cheaper evidence leaves the question open) and reprinted; choices on members whose role did not change are kept |
| `c` | on a group with other shots (`kin`): choose them all, by hand; again: let them go (Phase 11) |
| `v` | the keeper beside the file under the cursor, drawn in the terminal (sixel, kitty or iTerm2 graphics; a video shows the frame a third of the way in), with both paths and the file's words; any key back, `o` reveals the member. Where the terminal draws no pictures, both files open in the system viewer |
| `b` | the two pictures in quadrant blocks; again, sharp. Only where the terminal draws pictures **[CLAUDE, Phase 19]** |
| `o` | reveal the file in Explorer, selected (Finder on macOS; the folder elsewhere) |
| `g` | type a group's number, enter: the group at the top of the window |
| `/` | filter: the groups narrow, as the text is typed, to those with a path containing it (any case); enter keeps it, esc puts back the last one, an empty filter shows every group. The line under the screen says `14 of 612 groups` while it is typed; `a`, `space` counts, `n`, `m` and `p` work on the groups shown, and choices made in hidden groups are kept for when they show again. A group keeps its number (`g` to a hidden one says so) (Phase 16); the groups' title says `4 of 12` |
| `s` | the order: as listed (exact, near, video), most reclaimable first, by the keeper's folder; the cursor stays on its file (Phase 16) |
| `f` | on a file: its folder becomes the preferred home — every group with a member in it or below it takes the first such member for keeper (re-related, as `k` does) and the bottom line says `keeping in Photos\Library`; `f` on a file of that folder again takes the rule back and the keepers it changed with it. One key for what was one `k` per group (Phase 16) |
| `n` | the `would` lines of `milk --dry-run` for the selection, on the main screen, under the native command; enter comes back |
| `m` / `p` | a confirm line, `milk 12 → _milked · 2.87 MB  2 by hand   [enter] go  [esc] back`; enter acts on the selection — on the main screen, under the native command, `purge` with its VERIFY stage — then a bar: `enter back to the groups (3 left)   u undo it   q quit`, with `r retry N` when files were in use or refused and, after a purge, `m milk the N the bin refused into _milked` (Phase 10); `u undo it` appears only when the action changed something |
| `u` | reverse the newest change of this sitting (its own journal, by id), restore its groups, and come back; changes stack, so `u` again reverses the one before |
| `?` | the key card over the screen; `?` or esc again takes it away **[CLAUDE]** |
| `q` / esc / Ctrl-C | leave (esc closes the key card first); when nothing was changed, the `next` lines are printed so the typed forms sit in the scrollback |

Graphics: the protocol comes from the environment — kitty and Ghostty →
kitty graphics; iTerm2 and WezTerm → iTerm2 inline images; Windows
Terminal (`WT_SESSION`), foot and mlterm → sixel; otherwise none.
`DEDUPE_GRAPHICS=sixel|kitty|iterm|none` overrides it. The terminal is
not queried: a reply would arrive on the same input the keys come from,
and on Windows crossterm reads console input records, not the reply.
A sixel picture has a palette of its own **[CLAUDE, Phase 19]**: 255
colours, its pixels' colours split as median cut does — always the box
with the largest squared error, along its widest channel, at the cut
that leaves the least error on both sides — then moved by three rounds
of k-means; the pixels are mapped to it by Floyd–Steinberg error
diffusion on a serpentine path, and only the colours used are defined.
(The 216-colour cube with ordered dithering before it posterised skin
and skies; NeuQuant's sampled palette, tried in between, left gaps in a
sky that showed as contour lines, VERIFICATION § Phase 19.) The cell is
taken as the terminal reports it, or 10 × 20 pixels on Windows (the
cell Windows Terminal draws sixel on) and 9 × 18 elsewhere.

In the workspace the screen is written line by line, only the lines that
changed, and around the pictures that stay on it, never through them: a
picture is sent once and stays while the cursor moves within its group.
A picture that goes has its rows written through; kitty pictures, which
lie over the text, are deleted and the ones that stay placed again.
Whatever draws over the screen (the view, an action's lines, a resize)
has the whole screen, pictures included, drawn again after it.

Piped, or with stdin not a terminal, none of this runs: `find` prints
the `next` lines, as it always has.

### milk **[SPEC]**

`find`, then moves every confirmed duplicate into `<root>/_milked/`, created
if absent — the exact duplicates and the near duplicates `find` just
listed, by the same full suite. Confirmed means what it means for
`purge` (two families of evidence agree, RESEARCH §2.7); a near duplicate
the two hashes grouped and nothing confirmed prints as `kept~` with the
reason and stays — on real photographs that was two pictures of one
chessboard from different positions, which `milk` would otherwise have
moved. A `kin` member (another capture moment) is never moved.
The relative path under the root is preserved inside `_milked`
(`a/b/x.jpg` → `_milked/a/b/x.jpg`) so a milked tree can be inspected or
restored by hand **[CLAUDE]**. A name collision inside `_milked` appends
`(2)`, `(3)`, … before the extension **[CLAUDE]**. `_milked` is never
scanned, so running `milk` twice is idempotent.

Across volumes (Phase 10) **[CLAUDE]**: when a file is on another volume
than `_milked` — a folder of the root that is a mount point, or `_milked`
made a link to another drive to stage duplicates there — the system
refuses the rename, and the move becomes a copy that is flushed to disk,
read back and compared (BLAKE3) with the original, given the original's
times, and only then is the original deleted. If the original will not
delete, the copy is removed and the original stays. Such lines say
`copied across volumes`, a footer line counts them, the journal marks
them, and `--undo` crosses back the same way (`copied back across
volumes`).

A file that could not be moved prints `failed` with the reason in words:
`gone since the scan`, `in use by another program`, `permission denied`,
`copy to the other volume failed: …`. In the workspace, the bar after the
action offers `r retry N` for files that were in use or refused, and
after a purge, `m milk the N the bin refused into _milked` for files the
Recycle Bin would not take (a network drive, a volume without a bin);
each is a change of its own, undone by its own `u` (SC-07).

### purge **[SPEC]**

The full suite with byte-for-byte verification of each exact duplicate
against its keeper before the bin call, and the near-duplicate image and
video passes as `find` and `milk` run them. Near duplicates
cannot be byte-verified; `purge` bins one only when a second family of
evidence agrees with the two 64-bit hashes — PDQ (256-bit, Phase 2b) or
the geometric fit (Phase 6) — or, for a member PDQ admitted alone (both
sides' PDQ quality 50 or more and within 31, where the gradient hash
refused a resize; Phase 19), or one the deep descriptor admitted, when
the fit confirms it. Such lines carry `~` and the
distances, plus `fit 1.00  crop 95%` when the fit was the deciding
evidence. A member nothing confirmed prints as `kept~` with the reason
and stays. `purge` reports the OS bin it used and how
to undo. `--quick-search` skips the full hash and the near passes, never
the byte verification: a sample-level match whose bytes differ prints as
`kept   bytes differ from keeper` and stays **[CLAUDE]**. With a kind
token, only that kind is scanned (`img` → images and their pass, `vid` →
videos and theirs; no token → both).

### doctor **[SPEC]**

Checks and prints PASS / WARN / FAIL with a one-line fix for each:
terminal colour and Unicode support, terminal width, journal directory
writable, root readable and writable, `_milked` present and its size
(and whether it is on another volume than the root), folders of the root
on other volumes, the remembered skip list, Recycle Bin reachable,
`ffmpeg`/`ffprobe` and where they were found (videos, HEIC, AVIF; PATH
first, then where WinGet, Scoop, Chocolatey or Homebrew put them, or
beside `dedupe` itself — used from there when PATH does not name them),
HEIC and AVIF decoding (two built-in probe pictures decoded the way a
scan decodes them, their colours checked), files kept online only by a
sync client under the folder (WARN: they are not compared; Windows and
macOS, Phase 13), the optional model and its SHA-256 against the
published file (`docs/DEEP.md`), Windows long-path support when any path
exceeds 260 characters, and the state of the journals (pending, and any
file that could not be read). The write check creates and removes one
probe file in the root.

On a terminal the page is drawn as a run is **[CLAUDE, Phase 20]**: the
header on its plate, each check one line — its mark (`✔` in the done
green, `▲` amber, `✖` red), its name in the label column, what it found
dim — and what to do hooked under it (`└`), as a run's asides are; then
the verdict, `everything in place   16 checks` (or `usable, with the
notes above · 2 notes`, or `fix the marked lines before milk or purge`).
Piped, it prints the PASS / WARN / FAIL table scripts read.

On a terminal, with no model installed, the doctor ends on an offer,
keycaps as every bar's: `[enter] download the model · 93.6 MB · SHA-256
checked  [esc] leave` — curl fetches it into a `.part` beside its place,
its size and SHA-256 are compared with the published file's, and only
then is it kept; anything else leaves nothing behind. Any other key
leaves. No flag for it (Phase 16). The download is a run's line: `model`,
a track filling in the similar section's blue, the bytes.

---

### 2b. The batch pipeline (`dedupe batch PATH`) **[CLAUDE; the owner's direction of 2026-11-14]**

The direction: a folder that needs deduplifying is a large one — that is
how its duplicates got past its owner — and two thousand comparisons one
by one is worse than Explorer and a pair of eyes. The workspace (§2a)
stays for the hard cases and close review; `batch` is for the folder as a
whole: the pipeline and the path are all it asks.

```txt
 [dedupe] batch  D:\Pictures   recursive · all kinds

 ✔ files    2,378 in 116 folders · 720 MB                                      4 ms
 ✔ copies   646 in 631 groups · 207 MB                                       161 ms
 ✔ similar  180 in 174 groups · 28.7 MB · resized 115 · near copy 42 · …       39 s
 ✔ video    1 in 1 group · 116 KB · scaled                                    4.8 s

 236 MB reclaimable   827 files · 806 groups · 33% of 720 MB
 ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄
 ╰ clip_3.mp4 5.68 MB

 ✔ milk     827 moved · 236 MB into _milked                                   52 ms

 FROM  5 folders
 Backup (old drive)                437  ━━━━━━━━━━ all     copies · mirrors Pictures
 Phone… 2020-03\DCIM\Camera        181  ━━━━━━━━━━ all     copies · kept in 2020\01-Jan, 02-Feb, 03-Mar
 Downloads                         116  ━━━━━━━━━━ of 121  resized 115 · kept in 2019, 2020 · 24 folders
 Edits                              30  ━━━━━━━─── of 45   re-encoded 22 · kept in 2019, 2020 · 18 folders
 beside their keepers               63                     copies 28 · in 23 folders · near copy 34

 [o] open _milked  [u] undo it all  [enter] done
```

What it does, in order, with nothing asked:

1. **Scans the whole tree** below the folder (the `.` is implied),
   pictures and videos, with every pass `find` runs (§3a's sections, the
   same live lines).
2. **Keeps to one side of a pair of folders.** Where two folders share
   byte-for-byte copies, each group with members in both votes for the
   side its keeper is on (the keeper rule, `keeper.rs`); the side with
   more votes keeps all of them, and a group whose keeper was on the
   other side takes its first member on the winning side instead. A tie
   changes nothing; pairs are settled strongest first, a group's keeper
   moves once. A backup is emptied whole, not half kept by modification
   times. Lookalike groups keep their own keeper — the better picture,
   which a folder does not outrank. (`milk` and `find` keep the rule
   file by file.)
3. **Moves** every byte-for-byte copy and every lookalike two families
   confirm into `_milked`, the same rule as `milk` (§5), the tree's
   paths kept under it, under one journal named `dedupe batch PATH`.
   What nothing confirmed stays, said under the move as with `milk`.
4. **Says it by folder** — `FROM` and how many folders, then a line per
   folder files left, the most first (eight, the rest summed as `and N
   more folders · files · bytes`): the folder; how many left it; a bar
   of that against the files it held, `all` when it is empty now, else
   `of N`; what they were (`copies`, the lookalikes' words with their
   counts); where the files that stayed are. A folder whose subfolders
   carry the same names as the keepers' (`Backup\2019\01-Jan` beside
   `2019\01-Jan`) is raised to where the names part and said as
   `mirrors <folder>`; otherwise `kept in` and the keepers' folders —
   up to three by name, those under one parent as `parent\a, b, c`,
   else their top folders and how many. Copies that sat beside their
   keepers (`x - Copy.jpg`) are one line, `beside their keepers`, with
   how many folders.
5. **Ends on a bar**, on a terminal: `o` opens `_milked` in Explorer
   and comes back to the bar, `u` undoes the whole batch at once, enter
   is done. Piped, the way back is printed instead: `undo   dedupe
   --undo PATH`.

`-n` shows all of it without moving anything (`would move`, the folders
measured as they are). `img` or `vid` narrows it to one kind. Measured
on a 2,378-file library (1,523 photographs in year and month folders, a
backup of half a year inside it, a phone backup renamed by date,
downloads resized and re-encoded, edits, burst frames, copies beside
their originals, videos): 44 s on two cores, 827 files moved in 52 ms
(the same volume: renames), undone in 22 ms (VERIFICATION § Phase 18).

## 3. Output design — theme "MILK" **[CLAUDE]**

Two outputs. The default is the fold (§3a): a run as one line per pass,
live while it works, folded to its result, then the yield. `--verbose`
(`-v`) is the full output this section describes from "Rules" on: the
stage lines, every group and file, the totals, a line per file an action
takes. The owner's direction (2026-11-13): the full output stays, as
`--verbose`; the default is redesigned from the ground up — animated,
long lists of one kind folded into a single live line per section, each
section marked once it is done and checked, essential data without bloat.
The workspace (§2a) is drawn in the fold too: a line per group, the
cursor's group unfolded to the full output's lines for its files.

### 3a. The fold — the default output **[CLAUDE, Phase 17]**

```TXT
 [dedupe] find  D:\photos   recursive · images

 ✔ files    33 in 4 folders · 8.29 MB                                       0.0 s
 ✔ copies   2 groups · 2 copies · 339 KB                                    0.0 s
 ✔ similar  10 groups · 11 similar · 2.69 MB · mirrored 2 · resized 2       0.4 s

 3.03 MB reclaimable   13 files · 12 groups · 36% of 8.29 MB
 ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄
 █▄▃▂▂▂▁▁▁▁▁▁  largest  graf1.png 961 KB · shot_a.jpg 935 KB · rubberwhale1.png 358 KB

 next   dedupe milk D:\photos . img      move duplicates into D:\photos\_milked
        dedupe purge D:\photos . img     send duplicates to the Recycle Bin
        dedupe find D:\photos . img -v   every group and file
```

**The header.** The name on the brand's amber plate (dark letters on
`#FFB000`, drawn `[dedupe]` above), the command, the root, then depth · kind · quick · dry run,
dim, joined by `·`; the parts that say least drop first on a narrow line,
the root keeping 16 cells. A blank line under it.

**Sections.** In the order the passes run: `files` (the survey: reading
the folder, below), `copies` (SIZE → SAMPLE → HASH, byte for byte),
`similar` (DECODE → MATCH → FIT),
`video` (FRAMES → MATCH), `verify` (purge, byte for byte against the
keepers), then the action: `milk`, `purge` or `undo`. Each is one line,
in one of two states.

*Live*, while it works — drawn by a thread of its own at 25 frames a
second, so it moves while a stage is silent (a large file hashing):

- the orbit, `⢁ ⡈ ⠔ ⠢`: two dots opposite each other on the rim of a
  braille cell, a quarter turn every 90 ms — a file and its copy circling;
  its colour breathes between the section's hue and white over 1.1 s;
- the label, bold in the section's hue, a sheen crossing it every 1.8 s;
- the track, on a terminal 64 columns or wider (a fifth of the width,
  12–28 cells): toward a known total it fills with heavy rule `━` shaded
  from dark at its start to the hue at its edge, a half cell `╸` at the
  edge; ribs of light, one every four cells, run back through the fill
  against its direction, 3 cells a second at the stage's start and
  quickening smoothly to four times that at its end — the two
  augmentations that made a progress bar's wait read shorter (backward
  ripples and accelerating pulses, Harrison, Yeo and Hudson, CHI 2010)
  **[CLAUDE, Phase 19]**; with no total, a comet of seven cells, its
  tail fading into the groove `─`, runs along it;
- the stage's word (`reading`, `size`, `sample`, `hash`, `decode`,
  `match`, `fit`, `frames`, `verify`, `moving`, `binning`, `restoring`),
  or, waiting on one thing with no count, only what it waits on
  (`loading the deep model`, `looking for ffmpeg`), the count rolling
  toward its value (most of the way in a tenth of a second, so a burst
  reads as a roll and a stall as still), the total, then the time left
  (DECODE and FRAMES after 5 s, §3) or the file in hand (an action);
- the time since the section opened, right-aligned: milliseconds under a
  second (`<1 ms`, `551 ms`), where tenths would read `0.0 s`, then
  `1.2 s`, `14 s`, `11 m 3 s`.

*The survey* **[CLAUDE, Phase 20; the owner's direction of 2026-12-07:
"the same progress functions… explicitly themed in a similar but
different variant"]**. The first section reads the folder before any
file is opened, and on a large folder or a slow disk that is where the
time goes. It is drawn apart from the sections that work on what it
finds:

```txt
 ◴ files    ╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╸┄┄┄┄┄┄┄  reading 9,059 files · 47.6 MB · 416 folders · about 10 s left   12 s
   ┆ Scans › 2020 › 07                                                         761 files a second
   ┆ Camera Roll   ╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍┄        2,690 files     13.9 MB  ✓
   ┆ Phone Backup  ╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍┄┄┄┄┄┄        2,397 files     12.5 MB  ✓
   ┆ Pictures      ╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍        2,659 files     14.1 MB  ✓
   ┆ Scans         ╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍╍┄┄┄┄┄┄┄┄┄┄┄┄        1,373 files     7.13 MB  ◶
   ┆ 1 folder to read
```

- its colour is a surveyor's aqua (`#3ED6D0`), the files section's;
- its turn is a radar's sweep, `◴ ◷ ◶ ◵`, a quarter every 90 ms, where
  the working sections' orbit is two dots;
- its track is a surveyor's tape: heavy dashes `╍` over a light dashed
  groove `┄`, filling with the share of the tree read, a beam sweeping
  back and forth across it (1.6 s a pass) where the working sections run
  ribs back through a solid rule;
- the share read is Knuth's estimate for a tree searched depth first: a
  folder's share split evenly among its subfolders, counted when one with
  none is read; it only rises and ends at the whole. On a lopsided tree
  (three small folders beside one with most of the files) it runs ahead,
  so the time left is said only once the whole time it foresees has held
  within a fifth over three seconds, after 5 s;
- the words: `reading`, the files counted, their bytes, the folders read,
  the time left; the time on the right;
- under it, once it has run 0.6 s on a terminal with colour, Unicode, 20
  rows and 60 columns (the film strip's), the board, every row on a dashed
  rail `┆`: the folder in hand, from under the root down, and how many
  files a second; the root's folders that hold the most so far — the one
  in hand among them, its bar lit and its mark the sweep — each with a bar
  by bytes, its files, its bytes and `✓` once read; then the rest, `and
  296 more folders · 2,013 files · 12 in the folder itself · 3 folders to
  read`. Figures end where the line's clock does. The board never shrinks
  while the walk lasts.

It folds like every section: `✔ files  63,900 in 5,376 folders · 185 MB`.
Reading the folder is all it does: what each file is comes after, in
`copies`, whose SAMPLE takes a file's identity (for hard links) from the
same open that reads its sample — the separate pass that opened every
file sharing a size first was the minute a large folder sat at `size 0 /
N` on Windows (Phase 20, VERIFICATION).

*The darkroom* **[CLAUDE, Phase 19]**. When the similar pass has 60 or
more pictures to decode, on a terminal with colour, Unicode, 20 rows and
60 columns, a strip of film runs under its line while it decodes: the
pictures it reads go by on it, one taken every 110 ms, each a frame of
11 × 4 cells in quadrant blocks (a 4:3 picture fills it), the newest
entering at the right as the film slides left and eases into place, the
sprocket holes above and below travelling with it. A new frame develops
out of the dark over 0.52 s, its light parts first in the amber of a
safelight, then in their colours. Under the film, how fast it goes: a
trace of pictures a second over the last twenty seconds, the figure,
and the file in hand. The strip goes with the line when the section
folds; nothing of it stays in the scrollback.

*Folded*, when the section is done: the line is rewritten in place to

- its mark — `✔` found something; a dim `✔` done and found nothing;
  `▲` done with something to read (a timed-out file, the quick tier,
  unreadable files, a file an action could not take); `✖` failed;
- the label in the section's hue (dim when it found nothing);
- what it found, most important first, joined by a dim `·`, figures lit
  and words dim; the label is the noun (`files  33 · 8.29 MB`, `copies
  2 in 2 groups`); what does not fit the width drops from the right;
- its time, right-aligned. The next section opens on the line under it.

What each section says when it folds:

| section | segments, in order |
| --- | --- |
| files | count · bytes · not listed (warn) · skipped · under the size floor · online only · bin and system folders · empty |
| copies | copies beyond the keepers `in` groups · bytes they free · the quick tier (warn) · unreadable (warn) · hard links collapsed; or `no exact copies` |
| similar | the members milk and purge take (confirmed) `in` groups · bytes they free · timed out, need ffmpeg, ffmpeg could not decode (warn) · the tally · `with the deep model` · not decoded; or `none among N images` / `nothing to compare in N images` |
| video | as similar, for videos; `skipped: ffmpeg and ffprobe not found · dedupe doctor` (warn) without them |
| verify | N of M copies · `identical to their keepers, byte for byte`; those that differ (warn) |
| milk / purge / undo | N moved / binned / restored (`would move` in a dry run) · bytes and where to · could not be (danger) · left in place |

The tally is what the members are, by their words (§3) without the
figures — `resized 75%` and `resized 50%` count as `resized 2`; `another
shot, 05:06:08` as `another shot`; `similar, unconfirmed` as
`unconfirmed` — most common first, a tie in the order the listing shows
them. The members a section counts are the ones the actions take, so the
sections add up to the yield; the tally names the rest.

An action that could not take some files adds one line under its own:
`not taken`, then each file and its reason, as many as fit.

What an action left alone is said under its line, hooked to it (`└`) in
its text column: `N not confirmed` (near duplicates nothing confirmed)
with their names as far as the line goes and `choose by hand in dedupe
find` kept at its end; `N beside its RAW` (the camera's JPEG stays with
it); `N chosen by hand` (confirmed by a look, not by a second check);
`N copied across volumes` (each read back and compared before its
original was deleted). A copy whose bytes differed at verify is said on
the verify line, not again.

**The yield** (after the passes of `find`, `milk` and `purge`):

- the figure, bold white: what the actions would free, then the files it
  is, the groups, and its share of everything scanned;
- the gauge: lower half blocks `▄` across the width — everything
  scanned — on which every group has its share: kind by kind in section
  order, the largest first within a kind, each in its kind's hue,
  neighbours of two cells or more alternating between the hue and a
  deeper tone of it (the hue 45% of the way to the groove) so each is
  told from the next; a group of one cell is a sliver of its kind, in
  its hue (hundreds of small groups read as one run, not as stripes); a kind with any bytes gets a cell however small its
  share;
- under the gauge, the largest groups by keeper name and bytes, each
  hooked under its own share — `╰ name size` from one of its cells, or
  `name size ╯` ending on one where the room is to its left — two cells
  clear of each other, the name shortened in the middle (to 28 cells,
  then 8) to find a place. Three at most, largest first; the first that
  has no place ends them, so the names shown are always the largest.

On a terminal the yield is revealed over nine frames (0.36 s): the figure
rolls up from 0 B, the gauge pours from the left, each name comes when
its share is poured. Nothing to free: one line, `no duplicates · N files · bytes
checked`, or `nothing reclaimable · N groups listed to look at; none
confirmed`.

**After.** Notes that need words stay notes (a stalled ffmpeg's files,
what was left in place and why, the journal not written, an interrupt).
`find` then opens the workspace on a terminal, or prints the `next` lines
with a third: the same `find` with `-v`, every group and file.

**Hues.**

| section | hue |
| --- | --- |
| files | plate `#E8E4D8` |
| copies | amber `#FFB000` |
| similar | blue `#5FB3FF` |
| video | violet `#B48CFF` |
| verify | green `#7CD992` |
| milk | milk `#F6F3EA` |
| purge | coral `#FF7A59` |
| undo | blue `#5FB3FF` |

**Not a terminal** (a pipe, a file): no animation, the folded lines
only. **ASCII glyphs** (§3 below): marks `+ ! x`, gauge `#` on `.`,
hooks `^`, asides under `` ` ``, segments joined by three spaces. **No colour** on a terminal:
the shapes animate, the groove of the gauge is `▁`.

**Sharing the screen.** Anything else printed while a line is live (a
note, a warning) takes the same lock, clears the live line, prints, and
the line is drawn again under it on the next frame. Ctrl-C gives the
cursor back before the process ends.

### 3b. The full output (`--verbose`)

Rules the renderer enforces:

- Width-aware: every line is measured in display cells (`unicode-width`) and
  fitted to the terminal; long paths are shortened in the middle with `…`,
  never wrapped.
- One date column per listing **[CLAUDE, Phase 10]**: the keeper's date
  and each member's words start at the same cell in the GROUP, NEAR and
  VIDEO blocks alike, the column the widest words-and-evidence part of the
  whole listing leaves at the right edge; each block's path column takes
  what its own columns (dimensions, size; duration, codec) leave before
  it. A path keeps 32 cells while its block shows evidence numbers and 18
  while it shows dimensions or a codec; when the width is short the
  listing gives up the least it can across all blocks, measured by the
  worst column dropped and then the total: evidence numbers before a
  codec, a codec before dimensions. Aligning can cost one block a column
  it would keep alone (VERIFICATION, Phase 10 §8 has the widths). A path
  never shrinks under 12 cells; on a terminal that narrow a block's dates
  sit to the right of the shared column rather than cut its paths
  further.
  A stage line drops its rightmost segments rather than wrap (the in-place
  redraw cannot clear a wrapped line). A totals line whose policy part does
  not fit moves that part to an indented second line; a footer note longer
  than the width breaks at a space and goes on indented under itself
  (Phase 11), a path or command in it never cut.
- Colour: truecolour when the terminal is a TTY and `NO_COLOR` is unset;
  plain text otherwise. Windows virtual-terminal mode is enabled through
  crossterm at start.
- Glyphs: box-drawing and block characters only; the ASCII glyph set
  substitutes when stdout is not a terminal, when `TERM=dumb`, or when
  `DEDUPE_ASCII=1`. `NO_COLOR` alone keeps the glyphs. No emoji.
- Dates on `keep` lines are local calendar dates (what Explorer shows); the
  journal id is UTC.
- Progress is redrawn in place on one line per stage; a finished stage
  leaves its final line behind, so the scrollback reads as a record.
  DECODE and FRAMES, the stages that run for minutes on a large library,
  add the time left once they have run 5 s (`about 2 m 30 s left`),
  from the files done so far at the rate so far, rounded up to 5 s under
  a minute, 30 s under ten, then whole minutes (Phase 11, QOL-07); the
  other stages read and hash at disk speed and are not estimated.
- No background fills. Frames are single-weight `━`/`─` rules; a frame rule
  is the edge of its panel, nothing extends past it.

Palette:

| role | colour | used for |
| --- | --- | --- |
| plate | `#E8E4D8` | primary text |
| keep | `#FFB000` | keeper lines, selected menu item |
| dupe | `#8A8A8A` | duplicate lines, secondary text |
| rule | `#4A4A4A` | frame rules |
| ok | `#7CD992` | PASS, completed stage |
| warn | `#FFB000` | WARN |
| danger | `#FF4D4D` | FAIL, `purge` |
| info | `#5FB3FF` | counts, byte totals |

Result layout (`find`):

```txt
 dedupe find  D:\pics  recursive  all kinds
 ───────────────────────────────────────────────────────────────
 SCAN   ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━  12,480 files   38.2 GB   0.9 s
 SIZE   ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━   3,112 share a size
 SAMPLE ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━   1,904 share a sample
 HASH   ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━   1,771 confirmed            4.1 s

 GROUP 001   3 copies   24.1 MB each   48.2 MB reclaimable
   keep  2019\trip\IMG_0041.jpg                        2019-06-12
   dupe  backup\IMG_0041.jpg
   dupe  backup\old\IMG_0041 (1).jpg
 ───────────────────────────────────────────────────────────────
 612 groups   1,159 duplicates   11.4 GB reclaimable
   keep: not named or filed as a copy, then oldest
 next   dedupe milk D:\pics .     move duplicates into D:\pics\_milked
        dedupe purge D:\pics .    send duplicates to the Recycle Bin
```

Groups are ordered by reclaimable bytes, largest first, and numbered. Paths
are shown relative to the root. The keeper line carries its modification
date; duplicate lines do not repeat the size (it is in the group header).
On a terminal the `next` lines are replaced by the workspace bar (§2a);
piped, they carry the root as the user typed it (`.\_milked` when no PATH
was given) and never the `--quick-search` flag: a quick search is for
looking, the follow-up runs on full evidence. After a quick search that
saw images or videos, a `full` line names the full run. A hint's note is
shown whole or not at all; its command is never cut. An empty scan prints
SCAN and the totals only; a scan where nothing shares a size stops its
stage lines at SIZE.

What a run left out is said where it happens (Phase 10): the header
names the skip list and the size floor (`skip node_modules, *.tmp  min
100 KB`), and the SCAN line counts them (`3 skipped   41 under 100 KB`),
the files a sync client keeps online (`3,204 online only, not read`) and
the operating system's folders it never enters (`2 bin and system
folders left out`) (Phase 13, §5).

A file whose ffmpeg (or ffprobe) sends nothing for a minute is stopped
and left out of the run (Phase 13): its stage line counts it (`2 timed
out`) and a note under the totals names it (`timed out: clips/a.mp4, …
ffmpeg sent nothing for 60 s and was stopped; left out of this run`).
`DEDUPE_STALL` sets the minute in seconds, for a slow network share.

A video of ten minutes or more is decoded by the graphics hardware when
ffmpeg finds a decoder there, and in software when it does not or that
run fails; the frames are the same either way (Phase 14).
`DEDUPE_HWACCEL=0` keeps every file in software.

Near groups follow the exact groups and continue the numbering:

```txt
 NEAR 003   4 similar  +1 kin   542 KB reclaimable
   keep  photos\beach.png                  1000×750   436 KB   2019-06-12
   near  photos\export\beach_mirror.png    1000×750   444 KB   mirrored                d  0  p  0  q   8
   near  photos\export\beach.jpg           1000×750   45.9 KB  same picture            d  0  p  0  q   2  +GROUP 002
   near  photos\export\beach_crop.jpg      950×712    41.7 KB  cropped 95%             d 10  p  6  q  32  fit 1.00
   near  photos\beach_small.jpg            500×375    10.6 KB  resized 50%             d  0  p  0  q   4
   kin   photos\beach_next.jpg             1000×750   440 KB   another shot, 14:02:11  d  1  p  2  q   6
 ───────────────────────────────────────────────────────────────
 2 groups   3 duplicates   646 KB reclaimable   keep: not named or filed as a copy, then oldest
 1 kin   another shot: another moment, or another frame of its second; left alone
 1 near group   4 similar   542 KB reclaimable
   keep: shared moment, the RAW, most matched, most pixels, not a copy   dHash ≤10  pHash ≤14  PDQ ≤31 or fit ≥0.92 to act
```

The header counts the members beside the keeper, as the totals line does
(`+2 deep` when the deep tier added members, `+1 kin` for members taken
at another moment). Each member line says **what the member is**, in
words, before any number **[CLAUDE, Phase 8]**: `same picture` (the same
pixels in another file — an EXIF strip, a lossless re-save), `re-encoded`,
`near copy` (the hashes agree, the pixels moved a little — a consecutive
frame, a touch-up), `resized 50%`, `cropped 80%`, `letterboxed`,
`pillarboxed`, `with a border` (bars of one colour around the member's
picture that the keeper has not), `bars removed` (the other way round),
`rotated 90°`, `rotated +4°`, `mirrored`, `flipped`, `rotated and
mirrored`, `edited` (in through the descriptor and the fit), `looks
alike` (the descriptor's word alone — listed, left in place), `another
shot, 14:02:11` (a different capture moment; the day instead of the time
when the day differs), `another shot, same second` (one capture moment,
the names numbered apart by the camera — `IMG_0012`, `IMG_0013` — a
burst frame; Phase 11), `similar, unconfirmed` (the two hashes grouped it,
nothing confirmed it — listed, left in place). Two words at most. The
words are plain when the member will act and in the info colour when it
stays.

The evidence follows, dim: `d` and `p` are the dHash and pHash distances
to the keeper (of 64 bits), `q` the PDQ distance (of 256); `deep 0.83`
appears when the optional model is installed (`docs/DEEP.md`) and is the
SSCD cosine to the keeper; `fit 1.00` the geometric fit (RESEARCH §2.7)
where it was consulted — the better of the whole picture's correlation
and its cells' (a caption bar or a sticker sinks the one, not the other),
searched the right way round and mirrored; a member it found mirrored
says `mirrored` (Phase 11). The numbers are the first column to go when the
width is short (the path keeps 32 cells before they do, 18 before the
dimensions go); `+GROUP 002` says the member is itself the keeper of an
exact group, whose copies are listed there. A member the deep tier alone
brought in (cosine ≥ 0.70) prints with the verb `deep`; one the fit then
confirmed prints as `near` and acts. Under 0.70, down to 0.60, the
descriptor brings a member in only when the fit confirms it, and it then
prints as `near` and acts; one the fit does not confirm is not listed
(Phase 11; the totals line reads `deep ≥0.70 lists, ≥0.60 with the fit`).
A member whose EXIF capture moment differs from the keeper's, or that is
another frame of the same second, prints with the verb `kin`; `milk` and
`purge` leave `deep` and `kin` members in place and the totals lines say
how many of each there are. In the workspace, `c` chooses a group's `kin`
by hand (§2a).

Video groups follow, numbered on:

```txt
 VIDEO 004   4 similar   8.04 MB reclaimable
   keep  a.mp4              640×360   0:20   h264  4.63 MB  2026-11-08
   near  a_mirror.mp4       640×360   0:20   h264  3.24 MB  mirrored               d  0 p  0  q   2  tmk    -
   near  a_small.mp4        320×180   0:20   h264  95.3 KB  scaled 640→320         d  1 p  2  q   8  tmk 1.00
   near  a_trim4.mp4        640×360   0:16   h264  2.81 MB  trimmed 0:16 of 0:20   d 15 p 20  q 102  tmk 0.98
   near  a_sd_bars.mp4      800×360   0:20   h264  1.90 MB  pillarboxed            d  0 p  0  q   4  tmk 1.00
 ───────────────────────────────────────────────────────────────
 1 video group   4 similar   8.04 MB reclaimable
   keep: longest, then most pixels   tmk ≥0.8 groups, ≥0.9 bins, or frames q ≤31
```

The words first, as for images: `re-encoded`, `scaled 768→480` (picture
widths, inside any bars), `trimmed 0:30 of 1:20`, `longer, 1:20 of 1:30`,
`pillarboxed` / `letterboxed` (bars around the member's picture the
keeper has none of — black, or since Phase 11 any flat colour, and a
blurred, enlarged copy of the picture itself where it is much flatter
than the picture (platforms post a portrait clip that way); the frames
were compared inside them, which is why the
dimensions in the two columns need not agree), `bars removed`,
`mirrored`, `rotated 90°`, `similar, unconfirmed`. Then, dim, the
evidence: `d p q` are the medians over twelve sampled frames at fixed
fractions of the duration; `tmk` is the TMK level-2 score, `-` when the
mean features disagree so strongly that the offset search is skipped (a
mirror, or different content — the frames carry those). The keeper's
"most pixels" counts the picture inside the bars, and at a tie the file
without bars stays; then the higher bitrate, then the file not named or
filed as a copy, then the oldest. The DECODE/MATCH and FRAMES/MATCH stage lines report
images hashed, undecodable, flat-and-skipped, videos hashed, frames,
similar pairs and files grouped.

`milk` and `purge` print the same scan block, then one line per moved or
binned file in condensed form, then a footer with the journal id and the
undo command. A `moved` line carries only the source path: the destination
is always `_milked/<same relative path>`, so it is printed once in the
footer (as `.\_milked` or `<PATH>\_milked`); a renamed collision is the one
case that gets a word on the line (`as IMG_0041 (2).jpg`). The detail at
the right of an action line uses the same fixed-width distance layout as
the NEAR and VIDEO blocks, so the details line up as a column; the path is
shortened before the detail ever is. `--dry-run` prints the same lines prefixed
`would` and writes no journal. A `LIKELY` header (quick search) says
`files`, not `copies`, because the match is sample-level. A near duplicate
being moved or binned gets `moved~` / `binned~` / `would~` with its words
and distances; the footer states once what `~` means.

---

## 4. The menu (`dedupe` with no arguments)

Two pipelines and a folder **[the owner's direction of 2026-11-14:
"select their pipeline, enter their path; that's literally all you
need"]**. Drawn on the fold's theme (§3a): the name on its amber plate,
the build on the right, keycaps under it.

```txt
 [dedupe]  the deduplifier                                0.2.0 · 979cc5d

  ▸ BATCH     a whole folder tree, done for you
              copies and confirmed lookalikes into _milked · said by folder · one key undoes it

    REVIEW    every group side by side; you choose
              pictures, evidence and keys in the workspace

    again     D:\Pictures  batch
    undo      reverse the last change
    doctor    check this terminal, folder and tools

  [↑ ↓] choose  [enter] next  [q] quit
```

`BATCH` is chosen when the menu opens. Enter, then the folder:

```txt
 [dedupe]  batch

  FOLDER
  ▸ D:\Pictures_
    this folder, or type, paste or drop another

  [enter] run  [esc] back
```

The current folder stands dim until the first key replaces it; a pasted
path or a folder dropped on the window (Windows Terminal types it,
quoted) is taken without its quotes. Enter runs at once — `dedupe batch
PATH` (§2b), `dedupe find PATH .` for review (the whole tree; the
workspace follows, §2a), `dedupe --undo PATH`, `dedupe doctor PATH` —
with the folder left out when it is the current one. A path that is not
a folder stays on the step, `not a folder  D:\Picturs` under it. Esc
goes back; at the pipelines esc or `q` quits.

`again` (Phase 9) **[CLAUDE]**: `batch`, `find`, `milk` and `purge`
record their root, scope and kind in `recent.json` beside the journals
(never in the scanned folder); the line under the pipelines offers it in
the menu's words (`D:\Pictures  batch`, `D:\Pictures  review · images`),
and enter runs it at once — `batch` again after a batch, else `find`
there with the workspace after. It is not offered when there is no
record or its folder is gone.

**The person ends the session** **[CLAUDE, Phase 20; the owner's
direction of 2026-12-07: "the application should not close on its own"]**.
A run from the menu ends on the closing bar under what it printed —
`[enter] menu  [q] quit` — and enter is the menu again; q, esc or Ctrl-C
quits. After a batch that moved something, its own bar is the closing
bar: `[o] open _milked  [u] undo it all  [enter] menu  [q] quit`. Leaving
the workspace (`q`) lands on the closing bar too. The same holds for a
run with arguments in a console window the program opened itself
(started from Explorer, or a folder dropped on `dedupe.exe`), which
Windows closes the moment the program ends; enter there opens the menu.
A run from a shell ends as a command does, the prompt under it.

Scope and kind are not asked: `batch` and `review` take the whole tree
and every kind. The typed forms keep them (`dedupe find D:\pics img`).

`--undo` with several changes pending under the folder, on a terminal,
lists them newest first — `1  2026-11-09 08:57  dedupe purge … . vid   3
entries` — and reverses the one whose number is typed (enter alone: the
newest; esc: none). Piped, or with one change pending, it reverses the
newest, as before.

---

## 5. Safety model

- `find` and `--dry-run` never change the folder. They record the folder
  looked at (`recent.json`) and the skip list (`skip.json`) in the app
  folder, beside the journals.
- `milk` moves within the volume by rename; across volumes it copies,
  reads the copy back and compares it, and only then deletes the original
  (§2 milk). A file that cannot be moved is reported as `failed` with the
  reason and left where it is; the exit code becomes 2.
- `purge` verifies bytes before the bin call and never hard-deletes
  **[CLAUDE, Phase 13]**. On Windows the shell cannot be asked "recycle
  or fail": it deletes a file its bin will not keep outright, or asks in
  a dialog (VERIFICATION § Phase 13). So a file on a drive with no bin
  (removable, network, optical), on a drive whose bin is set to delete
  at once or under the `NoRecycleFiles` policy, or larger than the
  drive's bin cap, is refused before the shell sees it (`failed  the
  Recycle Bin refused it: this drive has none: left in place`, `… the
  file is larger than this drive's bin (5,120 MB) …`); every other file
  gets a second name in `_milked/.purging` while the shell works, and
  one the bin let go anyway is put back from it and refused. In the
  workspace a refused file is offered to `_milked`. Near
  duplicates are moved or binned only when two families of evidence agree
  — images: dHash and pHash with PDQ or the geometric fit, PDQ alone
  with the fit, or the deep descriptor with the fit; videos: TMK level 2 ≥ 0.9, or the three image
  hashes agree on the sampled frames — marked `~` on their line; the rest
  print as `kept~` in `milk` as well as `purge`. Two files with different
  EXIF capture moments are `kin` and never acted on; a camera RAW is never
  acted on by the near tier, and its camera JPEG twin stays with it unless
  chosen by hand. `--undo` restores binned files like any other entry.
- Every change writes one journal; `--undo` reverses it. No cache, no index,
  no lock file, nothing persisted in the scanned tree. `--undo` with nothing pending
  under its root names up to three other roots that have a pending
  journal, with the command that undoes each.
- Ctrl-C during a change stops it cleanly (§1); the journal covers every
  move made.
- Windows paths are shown and journaled without the `\\?\` prefix
  `canonicalize` produces; `_milked` is recognised whatever its letter
  case there.
- `_milked` and the app folder (journals, `recent.json`, `skip.json`, an
  optional model) are the only things `dedupe` creates.
- The operating system's trash and system folders are never entered, as
  `_milked` is not **[CLAUDE, Phase 13]**: `$RECYCLE.BIN`, `RECYCLER`,
  `RECYCLED`, `System Volume Information` (any letter case), `.Trash`,
  `.Trashes`, `.Trash-<uid>`, and the person's freedesktop trash
  (`$XDG_DATA_HOME/Trash`). A copy in the bin is a file already thrown
  away; elected keeper (it was the oldest), it made the live file the
  duplicate.
- A file a sync client keeps online only is not read **[CLAUDE, Phase
  13]**: reading even a sample downloads it. Windows marks it
  (`RECALL_ON_DATA_ACCESS`, `RECALL_ON_OPEN`, `OFFLINE`: OneDrive's Files
  On-Demand, Dropbox, iCloud for Windows), macOS too (`SF_DATALESS`:
  iCloud Drive); the walk reads the mark from the listing, opening
  nothing. Made local, such files are compared like any other.
- A journal is flushed to the disk before it takes its name (Phase 13):
  after a power cut it is the previous version or the new one, never an
  empty file.
- The optional model (`docs/DEEP.md`) admits members; on its own it only
  adds lines. A member it admitted moves or bins only when the geometric
  fit confirms it.
