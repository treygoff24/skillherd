# Changelog

All notable changes to this project are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/). Before 1.0, a minor version may
change the command line, the configuration or the library file formats.

## [Unreleased]

## [0.1.2] - 2026-11-30

### Changed

- Imports run `skills@1.9.1` instead of `skills@1.7.0`; the `npx` shim
  accepts only the new pin. That release declares Node.js 22.20 or newer.
- `search` ranks words by how rarely they occur in the catalog and prints up
  to five short results with a note when they are partial or limited.
  `info` prints one short result. Use `--json` or `--pretty` for the full
  reports.

### Fixed

- `update` leaves out a skill whose upstream folder has not changed. From
  1.7.5 on, `skills update` reinstalls every skill missing from disk, so a
  staged update got every skill back and refused a skill edited here even
  when upstream had nothing new. `update NAME --adopt NAME` keeps its download, so it takes
  upstream again even when nothing changed.
- `--adopt NAME` also takes upstream for the skill's edited harness variants
  (`.variants/`) and subagents instead of refusing them, so one run adopts
  the whole skill. The doctor hints for edited variants and subagents name
  that command, and `--adopt` with nothing staged names the recorded source.
- Codex renders use the configured canonical surface rather than the active
  account's `CODEX_HOME`. Link liveness follows profile aliases.
- `update` warns when a requested import differs from its record, even if
  upstream has nothing new. `info --help` distinguishes the library from
  project-local skills.

## [0.1.1] - 2026-10-23

### Fixed

- `doctor` no longer reports a missing skill for a policy row excluded on
  this machine's platform.

### Changed

- Replaced a timing-dependent concurrent-activation stress test with a
  deterministic test of lock contention and retry. The test checks that a
  waiting command reads policy after acquiring the lock and retains another
  command's additions. No runtime fix is claimed for the intermittent test
  failure, which was not reproduced during investigation.
- Updated human and agent setup guides to preserve existing config and
  skills, protect uninstall backups and parse library paths as JSON.
- Rendered copies are refreshed once with the new render version.

### Removed

- Pre-release installer migration and old shim recognition. The installer
  manages the current `skillherd` binary and its optional `npx` shim only.
- The `legacy_config` doctor notice and the `cell` platform aliases. Use
  `linux`, `!linux`, `--no-linux` and `linux-only` markers. Unknown marker
  names are ordinary text; rename old markers before rendering.

## [0.1.0] - 2026-10-23

First public release.

### Added

- `skillherd`: serve one plain-folder or Git skill library to Claude Code,
  Codex, pi and the shared `~/.agents/skills` folder, per a policy file kept
  in the library (`on`, `off`, `render`, `list`, `search`, `info`).
- Managed-entry ownership: the tool replaces or removes only entries it can
  prove it created, re-checked immediately before each change.
- Per-harness variants and harness and platform text markers, served as
  stripped copies; `skillherd strip` applies the same markers to any file.
- Upstream imports through `npx skills` in a scratch home (`install`,
  `update`, `remove`, `reconcile`), with import records, local-edit detection
  and a crash-safe replace protocol; GitHub release-asset imports.
- Opt-in serving of Claude Code subagents shipped with imported skills.
- Project activation (`add`, `drop`, experimental), diagnostics (`doctor`,
  `doctor --fix`), Git library sync (`sync`) and a machine-readable contract
  (`schema`).
- An optional `npx` shim (`install.sh --with-npx-shim`) and `skillherd npx`
  for routing pasted `npx skills` commands through the library.
- `install.sh`, which builds and installs the binary without overwriting a
  `skillherd` or `npx` it did not install.
- A skill that teaches agents to use the CLI (`skills/skillherd/SKILL.md`)
  and a setup guide for agents installing the tool (`docs/agent-setup.md`).
- Continuous integration on macOS and Linux.
