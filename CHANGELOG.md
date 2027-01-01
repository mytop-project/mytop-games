# Changelog

All notable changes to mytop-games. Versions follow [Semantic Versioning](https://semver.org/)
(in 0.x, only a new minor version may break the interface; CI's `semver` job enforces it).

## [Unreleased]

### Changed
- Pins mytop-sync 0d2f842 (0.6.3, libonii-sync) instead of e6bb104, so a program that links libonii-sync through `onii-sync-rs` has one sync-core in its graph and this crate's types match the library's (mytop-project/tracker#1035, #1041 slice C). No interface change.

## [0.7.0]

### Changed (breaking)
- Moves with mytop-sync 0.6.0, which calls windowcast's identity and pairing in the shared library libonii-windowcast through `onii-windowcast-rs` (mytop-project/tracker#1035, dynamic linking). `PeerId` in mytop-sync's types is now `onii_windowcast_rs::PeerId`; consumers update the family together. This crate's own interface is unchanged.
- Building or running anything that uses it needs libonii-windowcast 0.41 (the `libonii-windowcast0.41` package on Linux, `onii_windowcast.dll` on Windows, the APK's own `libonii_windowcast.so` on Android); `scripts/stage-windowcast-lib.sh` builds it for this checkout's tests and CI.

## [0.6.1]

### Changed
- Qualify and publish the same source through unstable, testing and stable channels; preserve existing version tags. The public API is unchanged.

## [0.6.0]

### Changed (breaking)
- Align shared library identities with the mytop-sync 0.5 family. Consumers must use the corresponding versions of saves, plugins and the device agent together.

### Added
- Select a unique standalone ROM source by exact library key before deduplication. Ambiguous game variants, disabled folders, and multi-file descriptor formats are refused instead of copying an unrelated file or incomplete game.

## [0.5.0]

### Changed (breaking)
- Use mytop-sync v0.4.0, which adds the `apps` protocol (Android apps following the person between paired devices,
  mytop-project/tracker#1012). Its core types are a new minor version, so a program moves mytop-sync, this library,
  mytop-saves and mytop-plugins together. Nothing else changed here. The engines merge that was pre-released as
  0.5.0-pre.1 (branch ci/merge-engines) continues as the next version after this one.

## [0.4.3]

### Changed
- Use mytop-sync v0.2.4 so the agent family shares the invitation-host cancellation fix and one set of core types. Consumer CI checks the released sync source with this candidate.

## [0.4.2]

### Changed
- Use mytop-sync v0.2.3 throughout the shared library family, including cancellable pairing and generation-owned discovery offers. Consumer CI resolves the coordinated family together before testing.

## [0.4.1]

### Changed
- The manifest names mytop-project and moves its pins to the renamed libraries (mytop-sync v0.2.2), so a program that pins this
  tag finds one source for each library (a crate under two URLs is two crates to Cargo). Same code otherwise.

## [0.4.0]

### Changed
- Pins mytop-sync v0.2.1 (was v0.1.6). games-scan's interface carries sync-core's types (`ScannedGame`, `Install`,
  `Marks`), so this is a new minor version. droidtop, droidtop-agent, mytop-saves and mytop-plugins move to mytop-sync 0.2
  together (mytop-project/tracker#573).
- Rust 1.91 is the oldest these crates build with (`rust-version` 1.85 -> 1.91), as mytop-sync 0.2.1 needs: Ubuntu's newest
  versioned rustc in noble-updates and jammy-updates, which Pythia builds with (owner, 2026-11-12). The lock takes the
  newest compatible version of every dependency.

## [0.3.1]

### Changed
- Builds with Rust 1.85 (`rust-version` 1.89 → 1.85): Pythia builds these crates with Ubuntu's rustc-1.85, as
  Launchpad does. 1.89 came from droidtop-agent b5e7094, only for std's `File::lock`, which mytop-sync 0.1.6 no
  longer needs. A new `msrv` CI job checks the workspace with 1.85, resolving dependencies to versions 1.85 can
  build, as a consumer's lock would.
- Pins mytop-sync v0.1.6 and mytop-engines v0.1.1, the releases that build with 1.85.

## [0.3.0]

### Changed
- **Keys:** a game with no store id is keyed `title2:` and its title's Lutris slug, the one title key on every device
  (mytop-project/tracker#870; the owner, 2026-11-05: "letters and digits only, but with space-to-hyphen conversion.
  Lutris's standard"). "Being a DIK" is `title2:being-a-dik`. Its old key (`title:being a dik`) is in `Found::aliases`,
  so a program links what it stored under it. Lutris's marks use the new key too. ROM keys (`rom:<system>/<words>`) do
  not change. No signature changes, but a program that takes this without linking the aliases sees each title-keyed
  game twice, hence a new minor version.

### Added
- `titles`: `slug` (Lutris's `slugify`, lutris/lutris `lutris/util/strings.py` at 4d9939e468de, re-implemented and
  tested against it), `title_key` and `rekey`. droidtop's `TitleKeys.slug` is the same function.

## [0.2.0]

### Changed
- **Breaking:** `Found` is `#[non_exhaustive]`; outside this crate make it with `Found::new(game)` and set the rest on
  the result (`base`, `prefix`, `engine`, `aliases`). A field added later is then not a breaking change
  (mytop-project/tracker#867). To move: replace `Found { game, base, prefix, engine }` with `Found::new(game)` and assign
  the other fields.
- Epic games are keyed by Epic's catalog id, `epic:<CatalogItemId>`, droidtop's key for the same game
  (mytop-project/tracker#871). The launcher's `.item` manifests carry it; for legendary and Heroic it comes from legendary's
  `metadata/<AppName>.json` (`metadata.id`). Without one, the key stays `epic:<AppName>`.

### Added
- `Found::aliases`: a game's other keys. An Epic game keyed by its catalog id has `epic:<AppName>`, the key this
  scanner gave it before, so a program can link the old key to the new one.

## [0.1.3]

### Added
- CI's `semver` job: `cargo-semver-checks` against the last release, so a breaking change fails unless its version and
  this CHANGELOG say so (mytop-project/tracker#867).

### Changed
- Built on mytop-sync v0.1.2 (cross-store links, mytop-project/tracker#798), so droidtop-agent can take mytop-sync v0.1.2 and
  link one sync-core. Nothing else changed.

## [0.1.2]

### Changed
- Built on mytop-sync v0.1.1, as 0.1.1 meant to be. 0.1.1 was released with its pins unchanged (still mytop-sync
  v0.1.0), so it is the same as 0.1.0; use 0.1.2.

## [0.1.1]

### Changed
- Built on mytop-sync v0.1.1 (sync-core 0.1.1: a forgotten device is told it is not paired), so a program
  using this library and mytop-sync links one copy of sync-core.

## [0.1.0]

### Added
- `games-scan`: the computer's scanner: stores, launchers, game and ROM folders, installed applications. Moved from droidtop-agent `0ec4110` `crates/scan` unchanged but for its package name (mytop-project/tracker#867 step 1).
