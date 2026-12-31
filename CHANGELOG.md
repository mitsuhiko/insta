# Changelog

All notable changes to insta and cargo-insta are documented here.

## Unreleased

- Fix `cargo insta review` and other commands failing with "Is a directory"
  when a directory's name ends in `.new`.  #990
- Fix `cargo insta pending-snapshots --as-json` panicking when a binary
  snapshot is pending.
- `glob!` now rejects patterns that end in a parent directory, such as
  `inputs/..`, and accepts names that only start with two dots, such as
  `..hidden`.  #970
- Fix `sorted_redaction()` and `Settings::set_sort_maps` panicking, or keeping
  the input order, when the sorted values hold a `NaN`, a newtype enum variant,
  or equal numbers of different types.  A `NaN` now sorts after `+inf`,
  whatever its sign bit, and a nested `-0.0` before `0.0`.  Values inside an `Option` or newtype now sort like other nested
  values: after every plain scalar, and by type and enum variant before value,
  so `Left(2)` sorts before `Right(1)`.  #587
- Fix text snapshots containing `\r\r\n` failing again after being accepted.
  Only one `\r` before a `\n` was removed when normalizing, so the written
  snapshot (with `\r\n`) normalized differently than the value it was written
  for.  All `\r` before a `\n` are now removed.
- Recognize edition 2024 merged doctests as doctests.  `cargo insta test`
  again warns that inline snapshots in doctests can't be updated, instead of
  silently passing, and file snapshots in merged doctests now fail with a
  message instead of being written to rustdoc's temporary directory, where
  they were lost.  Doctests marked `standalone_crate` work as before.
- Fix `**` redaction selectors with two or more segments after the wildcard
  (e.g. `.**.a.b` or `.**[].*`) spuriously matching paths too short to contain
  those trailing segments. The segments after `**` are matched against the end
  of the path, so a path shorter than that suffix is no longer treated as a
  match. #687
- When accepting an inline snapshot whose least indented lines are
  whitespace-only, write the literal so that the value matches it on the next
  run. How snapshots are compared is unchanged.
- Remove the trailing semicolon from the `assert_binary_snapshot!` macro body,
  which #940 missed, to avoid compiler warnings when used in expression
  position.
- Add the `INSTA_UNREFERENCED` environment variable, which sets the
  unreferenced snapshot behavior of `cargo insta test` like
  `--unreferenced` or `test.unreferenced` in the config file. #764
- Make `glob!` failures say what was searched. When nothing matches, the
  panic shows the pattern and the resolved base directory, and notes when
  that directory does not exist. An invalid pattern or an error while walking
  the files gives a clear message instead of an `unwrap` panic. A missing
  base directory or a walk error also no longer leaves `glob!` state behind,
  which made later snapshot failures in the same test binary pass. #398
- Fix JSON serialization of maps keyed by `char`, `bool` or finite float
  values, which panicked with "cannot serialize maps without string keys to
  JSON".  The keys are now written as strings, as `serde_json` does.
- Fix JSON serialization of maps keyed by `u64` values above `i64::MAX` or
  `u128` values above `i128::MAX`, which were written as negative numbers.
- Show both assertions' descriptions and info when snapshots disagree inside
  `allow_duplicates!`. #424
- Count snapshot failures only towards a `glob!` on the same thread. With the
  default parallel test runner, a failing snapshot in another test that ran
  during a `glob!` was counted by that `glob!`, so the failing test passed. A
  failing snapshot in a thread spawned inside a `glob!` closure now panics in
  that thread. A panic in a `glob!` closure, or a failure with
  `INSTA_GLOB_FAIL_FAST=1`, no longer breaks later snapshots and globs in the
  same test binary.
- With `INSTA_YAML_BLOCK_STYLE=1`, write an indentation indicator for literal
  blocks whose first line starts with whitespace. Without it, that whitespace
  was lost when the YAML was read back, or the snapshot file could not be
  parsed at all. `assert_yaml_snapshot!` output for such strings changes too,
  so those snapshots need to be accepted again, and affected metadata may need
  `--force-update-snapshots` once.
- Add a `review.inline_indentation` config option to `insta.yaml`. Set to
  `"nested"`, `cargo insta` writes the contents of multiline inline snapshots
  one level deeper than the line the `@` is on, rather than aligned with the
  macro. #951 (@joshka)
- `sorted_redaction()` now runs after all other redactions, so the sorted
  order no longer depends on values that another redaction replaces, whatever
  order the redactions are listed in. #683
- Fix accepting an inline snapshot whose value contains both a control
  character such as `\r` and a `"`. The escaped literal was written with `#`
  delimiters but without the `r` prefix (`@#"a\r\"b\""#`), which does not
  compile. #963 (@kevincommits)
- Fix `cargo insta test --exclude` still processing the snapshots of excluded
  packages. `--unreferenced=delete` deleted them, `--unreferenced=reject`
  failed, and `--accept` accepted their pending snapshots. `-p` with a glob or
  `name@version` now also finds the pending snapshots of the packages it
  matches.
- `allow_duplicates!` now accepts an `async { ... }` or `async move { ... }`
  block and returns a future that allows duplicate assertions across `.await`
  points. Before, the returned future ran outside of the allow-duplicates
  scope. #369
- Accepting an inline snapshot now keeps the permissions of the source file.
  On Unix, the file was left readable and writable only by its owner (`0600`),
  and an executable file lost its executable bit.
- Escape text direction characters, such as the `U+2068` and `U+2069` that
  Fluent puts around placeables, when writing inline snapshots.  rustc denies
  them in literals by default, so the test no longer compiled after accepting.

## 1.49.0

- Allow `Option<&OsStr>` snapshot names, such as `Path::file_name()`,
  without explicit string conversion. #929 (@dislogical)
- Add prebuilt `cargo-insta` binaries for ARM64 Linux
  (`aarch64-unknown-linux-gnu`). #942 (@aljohri)
- Fix JSON serialization of maps keyed by unit enum variants. Keys use the
  serialized variant name, including serde renames. #934 (@teddytennant)
- Remove trailing semicolons from serialization macro bodies to avoid
  compiler warnings when used in expression position. #940 (@Tiwalun)
- Mention `INSTA_UPDATE=always` in snapshot mismatch hints for file
  snapshots. #927 (@hiro-nikaitou)
- Update the lockfile's `tempfile` and `rustix` dependencies to fix builds
  with newer Rust toolchains. #939
- Fix `cargo insta test --all-targets --test-runner nextest` failing with
  "Can't mix --doc with other target selecting options". Like `cargo test
  --all-targets`, it no longer runs doctests. #460

## 1.48.0

- Add `strip_ansi_escape_codes` setting which removes ANSI escape sequences
  (color codes, cursor movement, etc.) from snapshot content before comparison.
  Requires the `filters` feature. #899 (@pierluigilenoci)
- Add opt-in support for YAML literal blocks for multiline strings in snapshot
  metadata fields such as `description` and `expression`. Set
  `INSTA_YAML_BLOCK_STYLE=1` to enable. #851 (@ivov)
- Setting `CI=true` normally makes `cargo insta test` behave as though `--check`
  was passed. Explicit snapshot handling options such as `--accept` now take
  precedence over this environment variable, allowing users to override this
  behavior if they want to. #924
- Fix `cargo insta test --profile` being forwarded to nextest as the nextest
  profile instead of the cargo build profile; it now translates to
  `--cargo-profile` for the nextest runner. Add `--nextest-profile` to select
  the nextest profile. #910
- Fix `cargo insta pending-snapshots` printing unusable `\\?\`-prefixed paths
  on Windows. The `--snapshot` filter now also accepts partial paths: any
  trailing path suffix of the snapshot file matches, so a bare
  `--snapshot my_test.snap` works. #904
- Accepting a binary snapshot no longer fails with `os error 2` when its data
  file is missing (e.g. gitignored and not committed). #914

## 1.47.2

- Restore `Send + Sync` on `Settings`, `Redactions`, and `Redaction` by
  reverting the `Arc` to `Rc` change from 1.47.0, which was semver-breaking.
  #873 #874
- Add `Send + Sync` bounds to `Comparator` trait for consistency with
  `Arc`-based storage. #872
- Add compile-time assertion to prevent future auto-trait regressions.

## 1.47.1

- Revert sorting of sequences in `sort_maps`. The change in 1.47.0 sorted all
  `Seq` values (including `Vec`), not just non-deterministic collections like
  `HashSet`, which was a breaking change. #876

## 1.47.0

- Add `Comparator` trait for customizing how snapshot values are compared. #872 (@dstu)
- Sort sequences in `sort_maps` to fix non-deterministic `HashSet` snapshots. #876
- Improve TOML serialization error message for unsupported types, suggesting `assert_json_snapshot!` or `assert_yaml_snapshot!` as alternatives. #880
- Remove unnecessary `Send + Sync` bounds from `Redaction`, allowing non-`Send` closures in dynamic redactions. #874
- Don't use `Arc` in `Settings` unnecessarily. #873 (@dstu)
- Upgrade `console` to 0.16 and MSRV to 1.66. #885
- Upgrade `toml-edit` to 0.25. #882 (@alexanderkjall)

## 1.46.3

- Fix inline escaped snapshots incorrectly stripping leading newlines when content contains control characters like carriage returns. The escaped format (used for snapshots with control chars) now correctly preserves the original content without stripping a non-existent formatting newline. #865

## 1.46.2

- Fix inline snapshot corruption with carriage returns. The `leading_space()` function incorrectly treated `\r` as indentation, causing carriage returns to be stripped from snapshot content. #866
- Remove `< 0.4.17` upper bound on globset dependency. #864

## 1.46.1

- Fix inline snapshot corruption when multiple snapshots appear inside `with_settings!` macro. #858

## 1.46.0

- Add `INSTA_PENDING_DIR` environment variable for Bazel and other hermetic build systems. When set, pending snapshots are written to a separate directory while keeping the source tree read-only. We are very open to feedback on this feature. #852
- Fix documentation for `test.runner_fallback` config key. #853

## 1.45.1

- Fix backward compatibility with TOML format produced by insta < 1.45.0. #849 (@chitoku-k)

## 1.45.0

- Add external diff tool support via `INSTA_DIFF_TOOL` environment variable. When set, insta uses the specified tool (e.g., `delta`, `difftastic`) to display snapshot diffs instead of the built-in diff. The tool is invoked as `<tool> <old_file> <new_file>`. #844
- Add `test.disable_nextest_doctest` config option to `insta.yaml`, allowing users to silence the nextest doctest warning via config instead of passing `--dnd` every time. #842
- Skip non-insta snapshot files in unreferenced detection. Projects using both insta and other snapshot tools (like vitest or jest) can now use `--unreferenced=reject` without false positives on `.snap` files from other tools. #846
- Collect warnings from tests for display after run. Ensures deprecation warnings are visible even when nextest suppresses stdout/stderr from passing tests. #840
- Update TOML serialization to be up-to-date and backwards-compatible. #834 (@spoutn1k)
- Support `clippy::needless_raw_strings` lint by only using raw strings when content contains backslashes or quotes. #828

## 1.44.3

- Fix a regression in 1.44.2 where merge conflict detection was too aggressive, incorrectly flagging snapshot content containing `======` or similar patterns as conflicts. #832
- Fix a regression in 1.42.2 where inline snapshot updates would corrupt the file when code preceded the macro (e.g., `let output = assert_snapshot!(...)`). #833

## 1.44.2

- Fix a rare backward compatibility issue where inline snapshots using an uncommon legacy format (single-line content stored in multiline raw strings) could fail to match after 1.44.0. #830
- Handle merge conflicts in snapshot files gracefully. When a snapshot file contains git merge conflict markers, insta now detects them and treats the snapshot as missing, allowing tests to continue and create a new pending snapshot for review. #829
- Skip nextest_doctest tests when cargo-nextest is not installed. #826
- Fix functional tests failing under nextest due to inherited `NEXTEST_RUN_ID` environment variable. #824

## 1.44.1

- Add `--dnd` alias for `--disable-nextest-doctest` flag to make it easier to silence the deprecation warning. #822
- Update cargo-dist to 0.30.2 and fix Windows runner to use windows-2022. #821

## 1.44.0

- Added non-interactive snapshot review and reject modes for use in non-TTY environments
  (LLMs, CI pipelines, scripts). `cargo insta review --snapshot <path>` and
  `cargo insta reject --snapshot <path>` now work without a terminal. Enhanced
  `pending-snapshots` output with usage instructions and workspace-relative paths. #815
- Add `--disable-nextest-doctest` flag to `cargo insta test` to disable running doctests with
  nextest. Shows a deprecation warning when nextest is used with doctests without this flag, to prepare `cargo insta` to no longer run
  a separate doctest process when using nextest in the future. #803
- Add ergonomic `--test-runner-fallback` / `--no-test-runner-fallback` flags to `cargo insta test`. #811
- Apply redactions to snapshot metadata. #813
- Remove confusing 'previously unseen snapshot' message. #812
- Speed up JSON float rendering. #806 (@nyurik)
- Allow globset version up to 0.4.16. #810 (@g0hl1n)
- Improve documentation. #814 (@tshepang)
- We no longer trim starting newlines during assertions, which allows asserting
  the number of leading newlines match. Existing assertions with different
  leading newlines will pass and print a warning suggesting running with
  `--force-update-snapshots`.  They may fail in the future.  (Note that we still
  currently allow differing _trailing_ newlines, though may adjust this in the
  future).  #563

## 1.43.2

- Fix panics when `cargo metadata` fails to execute or parse (e.g., when cargo is not in PATH or returns invalid output). Now falls back to using the manifest directory as the workspace root. #798 (@adriangb)
- Fix clippy `uninlined_format_args` lint warnings. #801
- Changed diff line numbers to 1-based indexing. #799
- Preserve snapshot names with `INSTA_GLOB_FILTER`. #786
- Bumped `libc` crate to `0.2.174`, fixing building on musl targets, and increasing the MSRV of
  `insta` to `1.64.0` (released Sept 2022). #784
- Fix clippy 1.88 errors. #783
- Fix source path in snapshots for non-child workspaces. #778
- Add lifetime to Selector in redaction iterator. #779

## 1.43.1

This release in identical in rust code to 1.43.0, but reruns the GitHub Actions
workflows, which failed to create a release within GitHub for 1.43.0.

## 1.43.0

- Add uppercase keyboard shortcuts for bulk operations in `cargo insta review`:
  `A` to accept all, `R` to reject all, and `S` to skip all remaining snapshots.
  #745
- `--unreferenced=auto` (or other relevant values) no longer cleans up pending
  snapshots. A bug where `cargo insta test --unreferenced=auto` would
  incorrectly pass on new pending snapshots has been fixed.
- Support specifying `cargo-nextest` bin with `INSTA_CARGO_NEXTEST_BIN`.  #721 (Louis Fruleux)
- Allow setting `INSTA_WORKSPACE_ROOT` at compile time. This is useful for reproducible binaries
  so they don't contain references to `CARGO_MANIFEST_DIR`. #726 (Pascal Bach)
- Qualify all references in macros to avoid name clashes. #729 (Austin Schey)
- Remove `linked-hash-map` and `pin-project` dependencies.  #742, #741, #738
- `cargo insta review` fails with a helpful error message when run in a non-TTY environment.

## 1.42.2

- Support other indention characters than spaces in inline snapshots.  #679
- Fix an issue where multiple targets with the same root would cause too many pending snapshots to be reported.  #730
- Hide `unseen` option in CLI, as it's pending deprecation.  #732
- Stop `\t` and `\x1b` (ANSI color escape) from causing snapshots to be escaped.  #715
- Improved handling of inline snapshots within `allow_duplicates! { .. }`.  #712

## 1.42.1

- Improved handling of control characters in inline snapshots.  #713
- Add pending deprecation warning for `--accept-unseen`. We've left an issue
  open at <https://github.com/mitsuhiko/insta/issues/659> eliciting feedback on
  whether anyone uses this for a few months.  A warning will now be printed when
  `--accept-unseen` is used, and we'll eventually remove the feature unless we
  get some feedback that it's useful.  #668

## 1.42.0

- Text snapshots no longer contain `snapshot_type: text` in their metadata.  For
  context, we originally added this in the prior release (1.41.0) to support
  binary snapshots, but some folks disliked the diff noise on any snapshot
  changes, and the maintainers' weighted votes favored reverting.  I apologize
  that this will cause some additional churn for those who used `cargo insta test
  --force-update-snapshots` to update their snapshots to the 1.41 format;
  running this again with 1.42 will remove those metadata entries.  To confirm:
  this doesn't affect whether snapshot tests pass or fail — the worst impact is
  some additional diffs in metadata.  #690
- Pending snapshots are no longer removed throughout the workspace by
  `cargo-insta` before running tests.  Instead, running a test will overwrite or
  remove its own pending snapshot.  To remove all pending snapshots, use `cargo
  insta reject` or run tests with `--unreferenced=delete`.  #651
- `insta::internals::SettingsBindDropGuard` (returned from
  `Settings::bind_to_scope`) no longer implements `Send`. This was incorrect and
  any tests relying on this behavior where not working properly. Fixes #694 in
  #695 by @jalil-salame

## 1.41.1

- Re-release of 1.41.1 to generate release artifacts correctly.

## 1.41.0

- Experimental support for binary snapshots.  #610 (Florian Plattner)

- `--force-update-snapshots` now causes `cargo-insta` to write every snapshot, regardless of whether
  snapshots fully match, and now implies `--accept`.  This
  allows for `--force-update-snapshots` to update inline snapshots'
  delimiters and indentation.

  For the previous behavior of `--force-update-snapshots`, which limited writes to
  snapshots which didn't fully match, use `--require-full-match`.
  The main difference between `--require-full-match` and the existing behavior of `--force-update-snapshots`
  is a non-zero exit code on any snapshots which don't fully match.

  Like the previous behavior of `--force-update-snapshots`, `--require-full-match`
  doesn't track inline snapshots' delimiters or
  indentation, so can't update if those don't match.  #644

- Inline snapshots only use `#` characters as delimiters when required.  #603

- Warnings for undiscovered snapshots are more robust, and include files with
  custom snapshot extensions.  #637

- Insta runs correctly on packages which reference rust files in a parent path.  #626

- Warnings are printed when any snapshot uses a legacy format.  #599

- `cargo insta --version` now prints a version.  #665

- `insta` now internally uses `INSTA_UPDATE=force` rather than
  `INSTA_FORCE_UPDATE=1`.  (This doesn't affect users of `cargo-insta`, which
  handles this internally.)  #482

- `cargo-insta`'s integration tests continue to grow over the past couple of versions,
  and now offer coverage of most of `cargo-insta`'s interface.

## 1.40.0

- `cargo-insta` no longer panics when running `cargo insta test --accept --workspace`
  on a workspace with a default crate.  #532

- MSRV for `insta` has been raised to 1.60, and for `cargo-insta` to 1.64.

- Added support for compact debug snapshots (`assert_compact_debug_snapshot`).  #514

- Deprecate `--no-force-pass` in `cargo-insta`.  The `--check` option covers the
  same functionality and has a clearer name.  #513

- Inline snapshots now use the required number of `#`s to escape the snapshot
  value, rather than always using `###`. This allows snapshotting values which
  themselves contain `###`. If there are no existing `#` characters in the
  snapshot value, a single `#` will be used.  #540

- Inline snapshots can now be updated with `--force-update-snapshots`.  #569

- `cargo insta test` accepts multiple `--exclude` flags.  #520

- `test` `runner` in insta's yaml config works.  #544

- Print a warning when encountering old snapshot formats.  #503

- Group the options in `cargo insta --help`, upgrade to `clap` from `structopt`.  #518

- No longer suggest running `cargo insta` message when running `cargo insta test --check`.  #515

- Print a clearer error message when accepting a snapshot that was removed.  #516

- Mark `require-full-match` as experimental, given some corner-cases are currently difficult to manage.  #497

- Add a new integration test approach for `cargo-insta` and a set of integration tests.  #537

- Enable Filters to be created from `IntoIterator` types, rather than just `Vec`s.  #570

- Implemented total sort order for an internal `Key` type correctly.  This prevents potential
  crashes introduced by the new sort algorithm in Rust 1.81.  #586

## 1.39.0

- Fixed a bug in `require_full_match`.  #485

- Fixed a bug that caused snapshot and module names to sometimes be inaccurate.  #483

- Insta will no longer error when attempting to remove snapshots that were already removed.  #484

- Added support for trailing commas in inline snapshots.  #472

- Don't pass `--color` in all cases to `libtest` any more to work around limitations
  with custom test harnesses.  #491

## 1.38.0

- `Filters` is now constructible from `IntoIterator`.  #400

- Change `std` macro calls to be fully qualified.  This fixes issues where
  the prelude was not used or the macros were overridden.  #469

## 1.37.0

- All macros for file snapshots should now handle trailing commas (but not yet inline snapshots)

- Vendored old `yaml-rust` dependency to avoid rustsec warnings.  #465

## 1.36.1

- Fix an ownership issue introduced in 1.36 with snapshot assertions.  #453

## 1.36.0

- Deprecate `INSTA_FORCE_UPDATE_SNAPSHOTS` env-var for `INSTA_FORCE_UPDATE`.
  The latter was documented, the former was implemented.  #449

- Add `require_full_match` option.  #448

- Deprecate `assert_display_snapshot!`.  #385

## 1.35.1

- Fixed a bug with diffs showing bogus newlines.

## 1.35.0

- Fixed a crash when a file named `.config` was in the root.
- Added new alternative `match .. { ... }` syntax to redactions for better
  `rustfmt` support.  (#428)
- The `--package` parameter can be supplied multiple times now.  (#427)
- Leading newlines in snapshots are now ignored to resolve issues with
  inline snapshots that were never able to match.  (#444)
- `cargo insta test` now accepts the `--test` parameter multiple times.  (#437)

## 1.34.0

- Snapshots are now sorted in the UI on review.  (#413)
- Re-organized repository to move `cargo-insta` into a workspace.  (#410)
- Fixed handling of `--manifest-path` with regards to virtual workspaces.  (#409)

## 1.33.0

- Added `--all-targets` parameter support to `cargo insta test`.  (#408)

## 1.32.0

- Added `--profile` parameter support to `cargo insta test`.

## 1.31.0

- Fixed a bug that caused `cargo insta test` not to report test failures.
- Suppress `needless_raw_string_hashes` clippy lint on inline snapshots.  (#390)

## 1.30.0

- Resolved a bug on Windows that caused `input_file` not to be written into the
  snapshots.  (#386)
- Snapshots are accepted when running with `--accept` even if a test outside
  insta fails.  (#358)
- Mark settings drop guard as `#[must_use]`.
- Write inline snapshots with atomic rename to avoid some rare races.  (#373)
- Pass `--color=...` to libtest to propagate color choices in more situations.  (#375)

## 1.29.0

- Fixed a rendering bug with snapshot display (lines were not
  rendered to the terminal width).
- Added `--exclude` option to `cargo insta test`. (#360)
- Inherit `color` option from a `CARGO_TERM_COLOR` environment variable (#361)

## 1.28.0

- Added `allow_duplicates!` to enable multiple assertions for a
  single snapshot. (#346)
- Ensure that expressions formatted with `rustfmt` use unix newlines.
- Added a way to disable diffing in review. (#348)
- Added three argument version of `glob!` to set a different base
  path. (#347)
- Added `rounded_redaction` to truncate floating point values. (#350)

## 1.27.0

- Fix an issue where the inline snapshot patcher could panic in
  certain situations. (#341)
- `cargo insta test` now correctly detects CI environments like
  `cargo test` does. In that case it will by fail rather than
  create snapshot update files. (#345)
- Added `cargo insta test --check` to force check runs. (#345)

## 1.26.0

- Make canonicalization in `glob!` optional to better support WASI.

## 1.25.0

- Added a way to disable the undiscoverable snapshots warning. By
  setting the `review.warn_undiscovered` config key to `false` a
  warning is never printed. (#334)
- Force updating snapshots will now not overwrite files that did not
  change. This improves the behavior for situations if that behavior
  is preferred as a default choice. (#335)

## 1.24.1

- Fix non working `--include-hidden` flag (#331)
- Fix incorrect mapping of `review.include_ignored` (#330)

## 1.24.0

- Added an insta tool config (`.config/insta.yaml`) to change the
  behavior of insta and cargo-insta. (#322)
- Renamed `--no-ignore` to `--include-ignored`.
- Added `--include-hidden` to instruct insta to also walk into
  hidden paths.
- Added new `--unreferenced` option to `cargo-insta test` which allows
  fine tuning of what should happen with unreferenced files. It's now
  possible to ignore (default), warn, reject or delete unreferenced
  snapshots. (#328)
- Resolved an error message about doc tests when using nextest with
  test targeting. (#317)

## 1.23.0

- Add a hint if snapshots might be skipped. (#314)
- Avoid extra newline in YAML snapshots. (#311)

## 1.22.0

- Added support for rendering some invisibles in diffs. This now also
  should make sure that ANSI sequences in strings are no longer screwing
  up the terminal output. (#308)
- Prevent inline snapshots to be used in loops. (#307)
- Support the `--target` option to `cargo insta test`. (#309)
- Globbing now adds directories as disambiguators into the snapshot
  suffixes. This allows patterns such as `foo/*/*.txt` without
  creating conflicts. (#310)

## 1.21.2

- Added missing parameters to `cargo insta test`. (#305)
- Fixed a sorting issue in hash maps for compound keys. (#304)

## 1.21.1

- Fix incorrect handling of extra args to `cargo insta test`.

## 1.21.0

- Fixed an issue that broke support for older rust versions. (#292)
- Added `cargo insta show` command to render a snapshot.
- Added support for compact JSON snapshots. (#288)

## 1.20.0

- `cargo insta` now supports nextest as test runner. (#285)
- The `glob!` macro now defers failures by default. (#284)

## 1.19.1

- Added support for numeric keys in JSON which regressed in 0.18.0. (#281)

## 1.19.0

- Removed `backtrace` feature.
- Removed `serialization` feature.
- `assert_json_snapshot!` and `assert_yaml_snapshot!` now require
  the `json` and `yaml` feature respectively.
- Doctests now emit a warning that inline snapshot updating is
  not supported (#272)
- Added support for `INSTA_GLOB_FILTER` to skip over tests expanded
  from a glob. (#274)

## 1.18.2

- Avoid the use of `#[allow(unused)]` in the macro. (#271)

## 1.18.1

- Fixed a regression in the JSON serialization format with newtypes and
  tuple variants. (#270)

## 1.18.0

- `Settings::bind` now can return a result.
- Expose the drop guard type of `bind_to_scope`.
- The `serde` dependency is now optional. While still enabled by default
  users need to opt into `yaml` and `json` features explicitly to regain
  support for it. To avoid the default `serde` dependency the default
  features just need to be disabled. (#255)
- Deprecated unused `serialization` features.
- Deprecated unused `backtrace` feature.
- Removed deprecated `Settings::bind_to_thread`.

**Breaking Changes / Upgrading:** If you are upgrading to serde 1.18.0 you will
receive deprecating warnings if you are using the `assert_yaml_snapshot!` and
`assert_json_snapshot!` macros. These macros will continue to function in the
future but they will require explicit opting into the `yaml` and `json` features.
To silence the warning add them to your `insta` dependency. Additionally the
`backtrace` feature was deprecated. It is no longer needed so just remove it.

## 1.17.2

- Remove an accidentally debug print output.

## 1.17.1

- Added support for nextest. (#242)
- Resolved an issue where inline snapshot tests in doctests refused to
  work. (#252)

## 1.17.0

- Fixed an issue in `cargo-insta` where sometimes accepting inline snapshots
  would crash with an out of bounds panic.
- Added new `filters` feature. (#245)
- Disallow unnamed snapshots in doctests. (#246)
- `with_settings!` macro now inherits the former settings rather than resetting. (#249)
- Added support for `Settings::bind_to_scope` and deprecated
  `Settings::bind_to_thread`. (#250)
- Added support for `minimal-versions` builds.

## 1.16.0

- Added `--no-quiet`/`-Q` flag to `cargo insta test` to suppress the
  quiet flag. This works around limitations with custom test harnesses
  such as cucumber.
- Update RON to 0.7.1.
- Improved ergonomics around `with_settings!`. It's now a perfect match to
  the settings object's setter methods.
- Added `description` and `info` to snapshots. (#239)
- Added `omit_expression` setting. (#239)
- Added improved support for running insta from doctests. (#243)

## 1.15.0

- Bump minimum version of Rust to 1.56.1. This was done because the used
  serde-yaml dependency no longer supports older versions of Rust.

## 1.14.1

- Update uuid crate to 1.0.0. (#228)
- Use inline block format also for strings of form `"foo\n"`. (#225)

## 1.14.0

- Fixed a bug that caused insta to panic if inline snapshot assertions
  moved since the time of the snapshot creation. (#220)
- `cargo insta test` now returns non zero status code when snapshots
  are left for review. (#222)
- Assertion failures now mention `cargo insta test`. (#223)

## 1.13.0

- Fixed a bug where an extra newline was emitted following the snapshot header.
- `assertion_line` is no longer retained in snapshots. (#218)

## 1.12.0

- Add support for sorting redactions (`sorted_redaction` and `Settings::sort_selector`). (#212)
- Changed snapshot name detection to no longer use thread names but function names. (#213)

**Upgrade Notes:**

Insta used to detect the current test name by using the current thread name. This
appeared to work well but unfortunately ran into various limitations. In particular
in some cases the thread name was truncated, missing or did not point to the current
test name. To better support different platforms and situations insta now uses the
function name instead.

This however changes behavior. In particular if you are using a helper function to
assert, a different snapshot name will now be used. You can work around this issue
by using a helper macro instead or to explicitly pass a snapshot name in such
situations.

## 1.11.0

- Trim down some unnecessary dependencies and switch to `once_cell`. (#208)

## 1.10.0

- Update internal dependencies for console and ron.

## 1.9.0

- `cargo-insta` now correctly handles the package (`-p`) argument
  on `test` when deleting unreferenced snapshots. (#201)

## 1.8.0

- Added the ability to redact into a key. (#192)
- Insta now memorizes assertion line numbers in snapshots. While these
  will quickly be old, they are often useful when reviewing snapshots
  immediately after creation with `cargo-insta`. (#191)

## 1.7.2

- Fixed an issue where selectors could not start with underscore. (#189)
- Allow passing arguments to `cargo test`. (#183)
- Avoid the use of `Box::leak`. (#185)
- When `INSTA_WORKSPACE_ROOT` is set, the value is used as the manifest
  directory rather than whatever `CARGO_MANIFEST_DIR` was set to at compile
  time. (#180)

## 1.7.1

- Removed an accidental debug print. (#175)

## 1.7.0

- Added support for u128/i128. (#169)
- Normalize newlines to unix before before asserting. (#172)
- Switch diffing to patience. (#173)

## 1.6.3

- Fix a bug with empty lines in inline snapshots. (#166)

## 1.6.2

- Lower Rust support to 1.41.0 (#165)

## 1.6.1

- Bump similar dependency to reintroduce support for Rust 1.43.0 (#162)
- Fixed custom extension support in cargo-insta (#163)

## 1.6.0

- Change CSV serialization format to format multiple structs as
  multiple rows. (#156)
- Improvements to diff rendering.
- Detect some snapshot name clashes. (#159)

## 1.5.3

- Replace [difference](https://crates.io/crates/difference) with
  [similar](https://crates.io/crates/similar).

## 1.5.2

- API documentation updates.

## 1.5.1

- Fixed glob not working correctly.
- Fail by default if glob is not returning any matches. Fixes #151.

## 1.5.0

- Add `pending-snapshots` parameter to `cargo-insta`.
- `cargo-insta` now honors ignore files. This can be overridden
  with `--no-ignore`.
- `cargo-insta` now supports the vscode extension.

## 1.4.0

- Add `--delete-unreferenced-snapshots` parameter to `cargo-insta`.
- Switch to the `globset` crate for the `glob` feature.
- When `INSTA_UPDATE` is set to `always` or `unseen` it won't
  fail on execution.
- Changed informational outputs also show on pass.

## 1.3.0

- Expose more useful methods from `Content`.
- Fixes for latest rustc version.

## 1.2.0

- Fix invalid offset calculation for inline snapshot (#137)
- Added support for newtype variant redactions. (#139)

## 1.1.0

- Added the `INSTA_SNAPSHOT_REFERENCES_FILE` environment variable to support
  deletions of unreferenced snapshot files. (#136)
- Added support for TOML serializations.
- Avoid diff calculation on large input files. (#135)
- Added `prepend_module_to_snapshot` flag to disable prepending of module
  names to snapshot files. (#133)
- Made `console` dependency optional. The `colors` feature can be disabled now
  which disables colored output.

## 1.0.0

- Globs now follow links (#132)
- Added CSV Support (#134)
- Changed globs to also include directories not just files.
- Support snapshots outside source folder. (#70)
- Update RON to 0.6.

## 0.16.1

- Add `Settings::bind_async` when the `async` feature is enabled. (#121)
- Bumped `console` dependency to 0.11. (#124)
- Fixed incorrect path handling for `glob!`. (#123)
- Remove `cargo-insta` from workspace and add `Cargo.lock`. (#116)

## 0.16.0

- Made snapshot names optional for inline snapshots. (#106)
- Remove legacy macros. (#115)
- Made small improvements to cargo-insta's messaging and flags (#114)
- Added new logo.
- Added `glob` support. (#112)
- Made `MetaData` fields internal. (#111)

## 0.15.0

- Added test output control (`INSTA_OUTPUT` envvar). (#103)

## 0.14.0

- Dependency bump for `console` (lowers total dependency count)
- Change binary name to `cargo insta` in help pages.

## 0.13.1

- Added support for `INSTA_UPDATE=unseen` to write out unseen snapshots without review (#96)
- Added the `backtrace` feature which adds support for test name (and thus snapshot name)
  recovery from the backtrace if rust-test is not used in concurrent mode (#94, #98)

## 0.13

- Add support for deep wildcard matches (#92)
- Use module paths for test names (#87)
- Do not emit useless indentations for empty lines (#88)

## 0.12

- Improve redactions support (#81)
- Deprecated macros are now hidden
- Reduce number of dependencies further.
- Added support for newtype struct redactions.
- Fixed bugs with recursive content operations (#80)

## 0.11

- redactions are now an optional feature that must be turned on to be used (`redactions`).
- RON format is now an optional feature that must be turned on to be used (`ron`).
- added support for sorting maps before serialization.
- added settings support.
- added support for overriding the snapshot path.
- correctly handle nested macros that might contain inline snapshots.
- use thread name as snapshot name for inline snapshots.
- use leading whitespace normalization for inline snapshots.
- removed `creator` and `created` field from snapshot metadata.
- removed the `_matches` suffix from all macros.
- added an `--accept` option to `cargo insta test`
- added `--force-update-snapshots` option to `cargo insta test`
- added `--jobs` and `--release` argument to `cargo insta test`.

To upgrade to the new insta macros and snapshot formats you can use
[`fastmod`](https://crates.io/crates/fastmod) and `cargo-insta` together:

```sh
cargo install fastmod
cargo install cargo-insta
fastmod '\bassert_([a-z]+_snapshot)_matches!' 'assert_${`}!' -e rs --accept-all
cargo insta test --all --force-update-snapshots --accept
```
