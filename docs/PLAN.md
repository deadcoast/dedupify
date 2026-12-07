# PLAN — one thread, modulated phases

Language: **Rust**. Reasons, in the open: single static binary on Windows
with no runtime to install; BLAKE3 and rayon give multi-core hashing at I/O
speed; crossterm gives raw-mode menus and Windows virtual-terminal colour
without a widget framework. Python with `rich` was the alternative; it loses
on cold-start time for "fast and punchy" commands and on hashing throughput
for large trees. Effort was not a factor either way — both were built from
scratch here.

Every phase ends with the agent running the binary in its own runtime on a
generated fixture tree and recording what it observed. Nothing is marked
done on the strength of compiling.

## Phase 1 — exact duplicates, full command surface   ← delivered 2026-11-05

- Grammar and pre-parser (`-dr`, `.` as all, order-independent tokens)
- Walker with kind filters, hard-link collapse, `_milked` exclusion
- Size → sample → BLAKE3 pipeline, parallel hashing
- Keeper policy
- `find`, `milk`, `purge` (exact tier + byte verification + Recycle Bin),
  `--dry-run`, `--quick-search`, `--undo`, `doctor`, `--help`
- Journal (write on change only; undo for moves and bin restores)
- Renderer: theme, width fitting, in-place progress, result layouts
- Interactive menu: five workflows, four steps, confirm-with-command
- Tests: grammar, size/sample/hash staging, keeper ordering, journal
  round-trip, path shortening; end-to-end runs on a fixture tree

## Phase 2 — near-duplicate images   ← delivered 2026-11-05

- `perceptual.rs`: decode with EXIF orientation, 288×288 luminance grid,
  dHash and pHash from the mathematics in RESEARCH §2, eight dihedral
  variants per image, quality gate
- `hamming.rs`: parallel linear scan and Multi-Index Hashing, tested to
  agree; crossover measured (4,000)
- `near.rs`: union–find grouping over exact keepers and singletons;
  near keeper policy
- `img` token switches the pass on for `find`/`milk`; `purge` runs it
  always; exact-only runs print the `img` form as a `near` line
- `tests/corpus.rs`: 150 generated photographs × 21 perturbations; the
  shipped thresholds (dHash ≤10 ∧ pHash ≤14) measured at 0 false
  positives in 480,525 negative pairs — table in VERIFICATION.md
- Phase 2b — delivered 2026-11-07: `pdq.rs`, a port of the reference
  (Jarosz filter, 64×64, 16×16 DCT band, median, DCT-domain dihedral
  variants), measured on the same corpus; `purge` bins a near duplicate
  only when PDQ ≤ 31 also holds against the keeper, `kept~` otherwise;
  `q` column on every near line; quality shown, not enforced (reasoned in
  RESEARCH §2.2b)

## Phase 3 — near-duplicate video   ← delivered 2026-11-07

- `video.rs`: `ffprobe` metadata; one `ffmpeg` stream per file (15 fps,
  288 grey, raw pipe); positional tier (12 sampled frames, full image
  signatures, medians on the modal orientation); TMK descriptor ported
  from the reference constants; level-1 gate, level-2 group/bin rule;
  union–find grouping; keeper longest → most pixels → bitrate → oldest
- `vid` token switches it on for `find`/`milk`; `purge` runs it always;
  exact-only runs print the `vid` form as a `video` line; missing ffmpeg is
  reported once and the exact tier still runs
- `tests/video_corpus.rs`: 16 synthetic sources × 12 edits; the README's
  0.7/0.7 measured at 19 false groups, shipped 0.8 group / 0.9 bin at 0 —
  table in VERIFICATION.md

## Phase 4 — optional deep tier   ← delivered 2026-11-07

- `deep.rs`: SSCD `sscd_disc_mixup` through `tract` (pure Rust); on when
  the model file is installed (`docs/DEEP.md`), no flag; `doctor` reports
  it; cargo feature `deep` (default on; 25.6 MB vs 2.9 MB without)
- Lists, never acts: deep-only members print as `deep`, `milk`/`purge`
  leave them; threshold 0.70 measured at 0 false positives on the corpus
  with a 0.03 margin, and one procedural false positive on the fixture
- Grouping: star-shaped attachment to 64-bit keepers (no deep edges in the
  union–find); near keeper policy now degree-first
- `measure_deep` harness for promoting the tier on real photographs

## Phase 5 — polish   ← delivered 2026-11-08

No new tier. Every command, token and flag run on a combined fixture tree
(exact copies, near images, near videos, decoys, empty files, a stale
`_milked`, an empty folder, a folder with nothing duplicated) at 80 and 120
columns, as a terminal and piped, in the Unicode and ASCII glyph sets, with
and without the model — every screen kept and read line by line
(VERIFICATION.md, Phase 5). What that reading found is fixed here, plus the
items below that reading the code found.

- Interrupt safety: Ctrl-C during `milk`, `purge` or `--undo` stops after
  the file in hand and writes the journal for what was done; the journal is
  brought up to date on disk every 250 ms while a change runs (atomic
  replace), so a hard kill loses at most that window
- Windows paths: the `\\?\` prefix `canonicalize` adds is stripped from
  every displayed and journaled path; `_milked` is matched
  case-insensitively there
- Dates in `keep` lines are local calendar dates (what Explorer shows); the
  journal id stays UTC
- Grammar: `img` and `vid` together is an error, not last-one-wins
- Menu: `q` quits from any choice step; Esc still steps back
- `--undo` with nothing pending under PATH names other roots that have a
  pending journal
- `purge --quick-search` still verifies bytes before binning (it skipped
  that); `purge img` / `purge vid` run only the pass their scan can feed
- Output: NEAR/VIDEO headers count members beside the keeper, as the
  totals do; path columns sized from the real tails, compact VIDEO columns
  at narrow widths; stage lines drop segments rather than wrap; totals
  lines split rather than wrap; `next` lines in the typed form without
  `--quick-search`; action-line details in fixed-width columns; no empty
  stage lines after an empty or singleton scan; "no exact duplicates" when
  only near or video groups exist; plurals
- Help and doctor text cover the deep model; the colour fix line no longer
  names a shell; doctor shortens long paths instead of wrapping and reports
  unreadable journal files
- The model path no longer follows `DEDUPE_JOURNAL_DIR`; `NO_COLOR` keeps
  the Unicode glyphs
- Docs read against the binary line by line; VERIFICATION.md Phase 5 holds
  the audit record

## Phase 6 — real photographs, the fit, the moment   ← delivered 2026-11-08

The first measurements on real photographs (98 OpenCV sample pictures,
4,753 pairs; four real clips with re-encodes) and what they changed:

- `tests/real_corpus.rs`: the library as it is (which pairs the rule
  groups, which PDQ confirms) and derivatives of real sources; the
  chessboard photographed from several positions was grouped by the two
  hashes (d 10, p 12) and refused by PDQ — a false move `milk` would have
  made
- `geometry.rs`: the geometric fit (band-passed normalised
  cross-correlation searched over crops, offsets, small rotations,
  letterbox and stretch) as a second, spatial-domain family of evidence;
  measured on both corpora, shipped at 0.92
- Acting rule: `milk` and `purge` act only on two agreeing families — the
  hash pair with PDQ or the fit, or the deep descriptor with the fit; a
  hash-pair member confirmed by neither prints `kept~` in both commands;
  the deep tier gains an acting path (letterbox: deep 0.78 + fit 1.00)
- `capture.rs`: EXIF capture moment; two files with different moments are
  `kin` — shown, never acted on; the near keeper is the member whose
  moment most of the group shares
- `docs/COMPARISON.md`: what here is the standard pipeline and what is
  not, against the tools one would otherwise fork

## Phase 7 — conformance, and the second real set   ← delivered 2026-11-08

Checking the two ported algorithms against Meta's recorded outputs, and
what the second labelled real set (Meta's fifteen TMK sample videos)
changed:

- `examples/pdq_ref.rs`: PDQ against the reference regression hashes —
  bit-identical (0 of 256 on all eight images, both JPEG decoders) once
  the reference tool's 512-px nearest-neighbour input is reproduced
  (`pdq::compute_tool`); the eight dihedral hashes at 0 bits
- `perceptual::PDQ_PREP`: the tool's input measured against the shipped
  prefiltered input on both corpora; the prefiltered input kept (half-size
  copies 98.3 % against 91.7 % on real photographs, rotations and mirrors
  100 % against 93–95 %); the tool's input kept behind `PdqPrep::Tool`
  for the check
- `examples/tmk_ref.rs`: TMK against the reference `.tmk` files — equal
  element for element to 6.1·10⁻⁵ on the reference's frames; level 2
  0.982–0.9999 on ours; level-2 pair scores within 0.013 of the reference's own
- Black bars (`video::detect_bars`): one keyframe-only `cropdetect` pass
  before the frame pass; frames hashed inside the bars; `bars` on the
  line. The reference's own hashes score the sample set's pillarbox pair
  at 0.738; with the bars found it scores 1.00 and the clip's nine
  exports are one group. The video keeper counts the picture's pixels,
  not the file's, and at a tie keeps the file without bars
- Windows execution on the author's machine (`runs/win/`): build, 79 +
  23 tests, the suite with the model, the real Recycle Bin round trip,
  and every command on a sample tree with the same numbers as Linux

## Phase 8 — the result is the workspace   ← delivered 2026-11-09

What a person got before this phase: a listing whose primary content was
`d 0 p 0 q 4`, then two text lines telling them to retype a command with a
full path; `milk .` on a folder where `find . img` had just listed fifteen
near duplicates answered "no duplicates". The brief's rule is the
operational experience; this phase builds it.

- **One rule for depth** (`actions::near_enabled`/`video_enabled`):
  `find`, `milk`, `purge` run the full suite; `img`/`vid` scope the scan
  and nothing else; `--quick-search` is the byte-copy tier and names the
  full run in one `full` line. The `near`/`video` hint lines are gone.
- **Words first** (`near::Relation::words`, `video::VideoRelation::
  words`): each member line says what the member is — `same picture`,
  `re-encoded`, `near copy`, `resized 50%`, `cropped 80%`, `letterboxed`,
  `rotated 90°`, `mirrored`, `edited`, `looks alike`, `another shot,
  05:06:08`, `similar, unconfirmed`; videos `scaled 768→480`, `trimmed
  0:30 of 1:20`, `pillarboxed`, `bars removed`. The evidence follows,
  dim, and is the first column dropped when the width is short; the path
  keeps 32 cells before it goes. Action lines use the same words.
- **The workspace** (`workspace.rs`): after `find` on a terminal the bar
  `m milk N → _milked  p purge N → Recycle Bin  n preview  k keeper  u
  undo  q quit`; every action works on the groups already on screen
  (`actions::act_milk`, `act_purge`, `act_undo`, split out of the
  commands); `k` re-elects a keeper and recomputes the group's relations
  (`NearGroup::set_keeper`, `VideoGroup::set_keeper`); `q` before a change
  prints the typed forms. Piped output is unchanged.
- Tests: `words_for` unit tests; e2e `one_rule_for_depth_quick_is_the_
  exception`, `video_pass_runs_for_plain_find_and_purge_alike`, and the
  pseudo-terminal `find_on_a_terminal_acts_from_the_result` (Unix, through
  `script(1)`).
- Not changed: the matching engine, the thresholds, the journal.

## Phase 9 — the workspace, deep   ← delivered 2026-11-09 (from IDENTIFIED 2026-11-09)

The result workspace becomes where all decisions happen: per-group and
per-member selection, several changes per sitting, a look at the file
before deciding, long results navigable; the doc set made coherent.
Items: SHELVED.md § Phase 9. What it became:

- **SC-01, SC-04** one doc set (`RESEARCH.md`, `VERIFICATION.md` restored,
  the byte-identical copies dropped, `docs/README.md` the index); the
  menu's Find caption current.
- **TECH-03** `workspace/state.rs`: the cursor, scroll, selection, modes
  (browse, go-to, confirm) and the effects a key asks for, with the screen
  composed from captured listing lines — 8 unit tests, no terminal.
  `workspace/mod.rs` is the shell: alternate screen, raw keys, effects.
- **QOL-01** a mark on every line (`■ □ ◧ ·`); space per file or per
  group, `a` all/none; unconfirmed members choosable by hand, counted and
  labelled `by hand` through to the action's footer.
- **QOL-02** changes stack: each action keeps the groups from before it;
  `u` reverses the newest by its journal id and restores its groups; the
  bar under an action offers back, undo, quit.
- **QOL-04** arrows, PgUp/PgDn, Home/End, `g` + number; a header comes
  into view with its first member.
- **NF-04** `o` reveals in Explorer (`/select,`), Finder, or the folder.
- **NF-03** `v` draws keeper and member side by side — sixel (own encoder,
  216-colour cube, ordered dither), kitty, iTerm2 — chosen from the
  environment, `DEDUPE_GRAPHICS` overriding; the system viewer otherwise.
- **QOL-03** `recent.json` beside the journals; the menu's `again` line.
- **QOL-05** `--undo` with several pending changes on a terminal: a
  numbered list, newest first, local times.
- Act layer: `act_milk`/`act_purge` take an item list (`default_items`
  for the commands, the selection for the workspace), `act_undo_which`
  takes a journal id, `Found::prune_missing` renumbers `+GROUP` links.
- Found while verifying, fixed: a VIDEO header counted unconfirmed
  members as reclaimable (`10.2 MB` on the sample where `milk` moves
  8.62 MB; now confirmed members only, as NEAR groups always were); the
  `--undo` journal line ran past the width under a long root (its command
  now shortens in the middle).

## Phase 10 — formats and filesystems   ← delivered 2026-11-10 (Linux-verified; QOL-10, TECH-07 and SC-08 built, their Windows run skipped by the owner and carried to Phase 12)

Phone and camera files decode (HEIC/HEIF/AVIF via ffmpeg, RAW previews);
`milk` survives volume boundaries; Windows-only paths (Ctrl-C, colour)
verified; doctor covers the new failure modes. Items: SHELVED.md § Phase 10.
What it became:

- **TECH-01** `decode.rs` owns every still decoder and picks the route by
  the file's bytes: the `image` crate; HEIF/HEIC/AVIF; RAW previews;
  ffmpeg for the rest (JPEG XL, PSD, a DNG without a preview). Every
  image extension the scan accepts is decoded; the DECODE line names the
  routes and the reasons for what it could not decode.
- **NF-01** `heif.rs` reads the container (grid tiles, `iden`, `clap`,
  `irot`, `imir` in association order, the Exif item) and ffmpeg decodes
  the tiles as an elementary stream, so a phone's tiled photo decodes on
  any ffmpeg with HEVC (and libdav1d or libaom for AVIF), not only on
  8.1+. `imir`'s meaning and the colour authority were measured
  (RESEARCH §2.9): the stream's own colour signalling decides.
- **NF-02** `raw.rs`: the embedded preview by a marker-chain-validated
  scan, the mid-size preview when one has the full shape, orientation and
  moment from the RAW's metadata (TIFF, Olympus/Panasonic magic, CR3
  boxes, the preview's EXIF). A RAW keeps its group, is never acted on by
  the near tier (`raw`), and its camera JPEG twin is a `pair`, left with
  it unless chosen by hand (RESEARCH §2.10).
- **CORE-05** `fsops.rs`: a move across volumes is copy, fsync, read
  back, BLAKE3 compare, times kept, then delete (the copy removed if the
  original will not go); journaled as `copied`; undo crosses back the
  same way.
- **SC-07** typed failures (`ActError`: vanished, in use, permission,
  cross-device, bin, other) on the `failed` lines and to the workspace,
  whose bar offers `r retry` (in use, refused) and, after a purge,
  `m milk the N the bin refused`, each an undoable change of its own.
- **QOL-06** `--skip NAME` (`*`, `?`), remembered in the app folder,
  `--unskip NAME|all`; named on the header, counted on the SCAN line.
- **QOL-08** `--min SIZE`, per run, carried by the `next` lines and
  `again`.
- **QOL-09** doctor: `_milked` and the root's folders against the root's
  volume; HEIC and AVIF decoded from two built-in probe pictures; the
  model's SHA-256 against the published file; the skip list.
- **QOL-10, TECH-07, SC-08** the launcher writes UTF-8 logs (read in
  place, no longer committed), runs a Windows Ctrl-C test
  (`GenerateConsoleCtrlEvent`, CTRL_BREAK to a child in its own process
  group; with a console present it fails rather than skip) and the
  real-format tests against the machine's ffmpeg, and photographs its own
  console after a live doctor. When its own pull changes the script, the
  new copy runs the rest of the run (the first Windows run of this phase
  ran the old steps on the new code).
- **One date column per listing** **[CLAUDE]**, found in the first
  Windows run's workspace: the keeper's date and each member's words start
  at one cell in the GROUP, NEAR and VIDEO blocks alike; each block's
  path column takes what its own columns leave, and the listing gives up
  the least it can when the width is short (CLI §3).

## Phase 11 — matching depth   ← delivered 2026-11-10

The carried measurement debts and the engine's known misses, measured on
real data — INRIA Copydays, Google's HDR+ bursts, 409 real cameras'
metadata, the owner's sample tree (VERIFICATION § Phase 11):

- **CORE-04** the deep threshold on real labelled copies: unrelated
  photographs top out at cosine 0.526 in 5.44 million pairs; `DEEP_MIN`
  stays 0.70 (the descriptor alone lists); a band down to
  `DEEP_FIT_MIN = 0.60` groups a pair only when the fit confirms it, and
  then it acts (crops to 40 % of the area 46.5 → 91.7 %); the band waits
  until every pair at 0.70 is made.
- **CORE-01, CORE-02** the fit also scores its cells (4 × 4, the worst
  quarter set aside) and searches the mirror image: a caption bar 20 →
  98 %, a mirrored crop 3 → 97 %; `FIT_MIN` held at 0.92.
- **CORE-08** fractions of a second agree at any precision (`117280`
  is `117`); a burst's frames — one moment, names a camera numbered apart
  — are `another shot, same second` (`kin`); dates with dots, dashes or
  slashes are read.
- **CORE-03** bars of any flat colour: when the black pass finds none, a
  second reads the keyframes' detail along each edge band; white, grey
  and dark-blue pillarboxes found in 75 of 75 real copies, a blurred
  copy of the picture in 7 of 25, no bars in any of 79 clips without.
- **CORE-06** a third 64 KiB sample at the middle of a file over 1 GiB.
- **CORE-07** the keeper is the file not named or filed as a copy, then
  the oldest; near and video groups put the same marks after their own
  criteria (RESEARCH §5).
- **NF-05** `c` in the workspace chooses a group's other shots, by hand,
  to cull a burst; the "keep the sharpest" option was measured against
  HDR+'s own choice of frame (40 % agreement, the first frame 62 %) and
  not shipped.
- **TECH-02** a JPEG decoded reduced inside its DCT, measured on real
  phone and camera JPEGs and not shipped: 1.3× faster at 12 MP and no
  faster under 9, and a file's own PDQ moved up to 22 bits, with no
  margin gained against its copies; the route stays in its harness.
- **QOL-07** DECODE and FRAMES show the time left once they have run 5 s.
- Found while verifying: footer notes break at the width instead of
  running past it; the `~` legend no longer calls a by-hand row
  confirmed; the near policy label fits 80 columns.

## Phase 12 — structure and CI   ← delivered 2026-11-12

The code shaped for what it became: actions/render/video split, a shared
group interface, the `unwrap()` audit, in-tree benchmarks, pseudo-terminal
tests on Windows, CI on Linux and Windows, and the Windows verification
Phase 10 carried (Ctrl-C, UTF-8 logs, console colour). Items: SHELVED.md
§ Phase 12.

Delivered (VERIFICATION § Phase 12):

- **SC-02, SC-03, TECH-06** `actions`, `render` and `video` are folders of
  modules by concern — scan / plan / act / undo, the stage lines / the
  listing / the totals / the hints, probe / TMK / bars / grouping — with
  every line of the old files accounted for.
- **SC-05** a `GroupView` over the exact, near and video groups; the
  workspace no longer counts offsets across three lists.
- **SC-06** no `unwrap()` outside tests (18 before), and clippy denies a
  new one.
- **TECH-05** `tests/bench.rs` times each stage on a fixed generated
  corpus.
- **TECH-08** CI on Ubuntu and Windows, with ffmpeg: fmt, clippy with
  and without the deep tier, the suite both ways, the doctor.
- **TECH-04** the workspace driven by keys through a Windows pseudo
  console, green in CI (the first run found the child drawing into the
  test's own redirected output).
- **TECH-07** Ctrl-C on Windows verified in CI by its own words; **SC-08**
  by the 2026-11-11 Windows run.
- **QOL-10** colour's enablement path tested through the console host
  (`a_terminal_gets_colour`), and the picture from the owner's Windows
  Terminal with every theme colour measured exact. The launcher now finds
  the window a handed-off console is shown in.
- Found while verifying: a note under a PASS in the doctor is as quiet
  as its detail.

## Phase 13 — the real disk   ← delivered 2026-11-12

What a scan meets on a person's own drives and a run must survive.
Items: SHELVED.md § Phase 13. Delivered (VERIFICATION § Phase 13):

- **CORE-09** the operating system's trash and system folders are never
  entered (a copy in the bin had been elected keeper over the live
  photo, IDENTIFIED M1); the SCAN line counts them.
- **CORE-10** files a sync client keeps online only are not read
  (Windows recall and offline marks, macOS dataless); counted, and the
  doctor warns.
- **CORE-11** a clock on every ffmpeg and ffprobe child: silent for a
  minute (`DEDUPE_STALL`), stopped, counted `timed out`, named.
- **TECH-09** the journal flushed to the disk before its rename.
- **TECH-11** the Recycle Bin refusing a file, driven in CI — and what
  it found: on Windows a file larger than the bin's cap made `purge` wait
  on the shell's "delete permanently?" dialog, and without that dialog
  the shell deletes it outright. `src/recycle.rs` refuses before the
  shell what the bin will not keep (no bin on the drive, delete-at-once,
  over the cap) and guards every other file with a hard link, putting
  back one the bin lets go.
- **SC-11** the docs say where ffmpeg is looked for.
- Found while verifying: the DECODE line names why images did not decode
  even when nothing is left to compare; the colour test reads the last
  colour set, not the last escape (CI had failed it on Windows since
  Phase 12's last commit).

## Phase 14 — cost at scale   ← delivered 2026-11-12

Numbers from real use before changes to speed: the bench on real
photographs and videos, with the model, its peak memory, and 100,000
files, here and on the owner's 16 threads; then the fit's search, long
video's decode and the deep tier's throughput, each measured before and
after against the decisions it must not change. `near.rs` split first,
as `video` was. Items: SHELVED.md § Phase 14. Delivered (VERIFICATION §
Phase 14): the bench takes real folders, times the model and reads peak
memory per stage, and runs 100,000 files; `near` is four files; the fit
searches on summed-area tables (scores identical) and decodes a JPEG at a
quarter or an eighth for its thumbnail, a keeper's thumbnail once per
group (camera-size pairs 2.8× faster, no decision changed); a long video
takes its share of the machine's threads, starts first, and asks for the
graphics hardware's decoder with software behind it; batched inference
was measured bit-identical and slower, so the deep tier stays one
picture per inference. Open: the bench on the owner's machine
(`runs\win\RUN_BENCH.cmd`), real 1–2 hour videos, a GPU.

## Phase 15 — matching debts   ← delivered 2026-11-12

The measurements Phase 11 left open for this pass: PDQ at a fixed working
size, the near keeper's degree against the copy marks, dark blurred bars
on video, and the ONNX export's agreement with Meta's published model.
Items: SHELVED.md § Phase 15. Delivered (VERIFICATION § Phase 15): PDQ
hashes every file at 576 × 576 (copies at 70–25 % from 46–56 bits at
most to 18–36, mirrors 62 → 6, strangers no closer than 84); the keeper's
degree counts matches PDQ confirms, and within one the picture and the
copy marks decide; a copy chained into a stranger's group gets its own
(CORE-17, found by Phase 14: 1,000 of 1,000 planted copies acted on); a
black band with detail goes to the flat pass and a flat picture holding
the black one wins (one ambient copy right, four no longer wrong, a
black-framed one 0.56 → 0.99); the export agrees with Meta's model to
six decimals. Open: the four ambient copies, for an edge detector.

## Phase 16 — the workspace at size   ← delivered 2026-11-13

A result of hundreds of groups worked the way a person works it: sorted
and filtered, a preferred folder kept in one key, every line inside a
narrow pane, a resize mid-sitting, `v` photographed in Windows Terminal,
and the deep tier installed from the doctor. Items: SHELVED.md § Phase 16.
The launcher's pictures (TECH-13) decided QOL-13 and showed a filter
drawing the wrong group; both are fixed in Phase 17, and the launcher's
`pictures` line checks them on the owner's next run.

## Phase 17 — the fold: the output redesigned   ← delivered 2026-11-13 (owner's direction, 2026-11-13; the launcher's first run on Windows is the owner's next `RUN_VERIFY.cmd`)

The owner's direction after the Phase 16 run: the output comprehensively
redesigned, start to finish — the full output kept, as `--verbose`; the
default a new, animated output that is the product's flagship, essential
data without bloat; long lists of one kind folded into one live line per
section, marked once the section is done and checked; the same for
`RUN_VERIFY`, one line per workflow, its update step saying plainly what
was updated. The design is CLI.md §3a; the workspace's §2a; the
launcher's in VERIFICATION § Phase 17. Items: SHELVED.md § Phase 17.
The owner's first run of the new launcher (2026-11-14) verified 13 of 13
and showed the workspace — the screen `find` opens on a terminal —
unchanged; OUT-05 draws it in the fold. Judged still the same in
skeleton (a list of text lines), the workspace was rebuilt as two
framed panels, the groups and the comparison — the two files as
pictures, their evidence as meters (OUT-06).

## Phase 18 — the batch pipeline   ← delivered 2026-11-14 (owner's direction, 2026-11-14)

The owner's direction: the workflow built so far is right for small
folders and close review, and wrong for what most folders are — large;
that is how their duplicates got past their owners. A pipeline for the
whole folder: pick it, give the path, nothing else asked; the in-depth
output stays for the hard cases. Earlier the same day: thirteen keys
listed under the workspace in plain words is not a design (OUT-07). The
design is CLI.md §2b and §4; the keys' §2a. Items: SHELVED.md § Phase 18.

## Phase 19 — what large folders show   ← delivered 2026-11-14 (owner's direction, 2026-11-14)

The owner's direction on three findings from the batch pipeline's first
runs: the workspace's pictures in blocks become a display option and the
terminal's own sharp pictures the default (OUT-09, OUT-10); the
lookalikes a large folder still hid — "sniff, find, fix" (CORE-18: five
resized copies the gradient hash refused; crops measured and left to the
deep tier, said by `batch`, NOTE-01); and the time a large folder takes,
cut (TECH-16) and then made to pass — "visuals and animation that is
more than necessary… BE CREATIVE" (OUT-11 the darkroom, OUT-12 the
ribs). The design is CLI.md §2a (pictures, `b`, graphics) and §3a (the
track, the darkroom); the evidence RESEARCH § 2.2b. Items: SHELVED.md §
Phase 19.

## Phase 20 — the wait before the work, the session's end, the polish   ← delivered 2026-12-07 (owner's direction, 2026-12-07)

The owner's direction after testing small, medium and large folders
("live tested, confirmed operational"): the CLI's UI and visuals
polished now that the operations work (OUT-15); the downtime after a
folder is chosen, which felt like a hang (CORE-19: the hard-link pass that
opened every file sharing a size before SAMPLE could say anything;
OUT-14: the other quiet waits; TECH-17: the steps after the scan that
walked or asked the disk again); the same progress functions for the
reading of the folder, themed as a variant of its own so the two are told
apart (OUT-13, the survey); and the application closing only when the
person quits it (QOL-14). The design is CLI.md §3a (the survey, the
waits), §4 (the session's end), §doctor; the evidence VERIFICATION §
Phase 20. Items: SHELVED.md § Phase 20.

## Docs chain

```txt
[IDENTIFIED + PLAN] -> [SHELVED] -> [TODO]
```

`IDENTIFIED.md` is the review; this plan holds the milestones;
`SHELVED.md` orders the review's items under the milestones; `TODO.md` is
the milestone in progress. When TODO is done, the next milestone comes
from SHELVED; when every milestone here is delivered, a new IDENTIFIED
pass runs.

## Standing rules

- No cache, index or lock file is ever written on a scan.
- A change writes exactly one journal; `--undo` consumes it.
- Thresholds ship only after they are measured on a corpus in the phase
  that introduces them.
- A tier acts (moves or bins) only when two independent families of
  evidence agree: the two 64-bit hashes with PDQ or the geometric fit,
  PDQ alone with the fit (Phase 19), or the learned descriptor with the
  fit. A single family lists. Two files
  that state different capture moments are never acted on, and neither is
  a camera RAW by the near tier (Phase 10). In the workspace a person may
  choose a listed file by hand — their look is the second family for that
  file, and every line and footer says so. A RAW cannot be chosen;
  another shot (another capture moment, or another frame of its second)
  only all together through `c`, a person culling a burst (Phase 11).
- A move never leaves two files or none: across volumes it is a verified
  copy whose original is deleted last (Phase 10).
- CI runs once per phase, at its delivery (`[ci]` in the commit message),
  or by hand; work in between is verified here and pushed in batches, not
  after every change. A Windows-only fix that needs CI waits for the
  delivery run unless it blocks the phase.
- New flags need a reason stronger than convenience; the menu is two
  pipelines and two tools (plus `again`, the last folder), and asks for
  the folder and nothing else (Phase 18).
