# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic
Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- Update `clap-sys` to v0.6.0 (CLAP 1.2.10).
- Treat `CLAP_PARAM_IS_ENUM` without `CLAP_PARAM_IS_STEPPED` as an error.
- Recognize top-side surround channels `CLAP_SURROUND_TSL` / `CLAP_SURROUND_TSR` when recording channel maps.

### Fixed

- Continue `process-varying-sample-rates` after a clean `activate() -> false` refusal,
  list refused and successfully processed rates in the failure report, and still fail
  the test when any rate was refused ([#57](https://github.com/free-audio/clap-validator/issues/57)).
- Name CI archives from all git tags so inner tarballs match the release version.
- Pack the macOS universal binary at the tarball root instead of under `binaries/`.
- Emit a `ParamsClear` callback event from `clap_host_params::clear()`.
- Emit a `PresetLoadLoaded` callback event from `clap_host_preset_load::loaded()`.
- Fixed inverted .CLAP extension check when scanning for plugins.
- Fixed child processes leaking on test/fuzz timeout.
- Fixed errorneous main process panic on `exit(0)`.
- Fix divide by zero in `param-conversions`.
- Remove `hidden` check when generating parameter automation events.
- Fixed deadlock in preset discovery metadata receiver.
- Fixed errorneous `param-set-events` test fail if no parameter actually got changes due to randomness.
- Fixed preset discovery tests rejecting valid absolute paths on Windows.
- Fill `bar_start` and `bar_number` on `clap_event_transport`.
  
## [0.4.1] - 2026-07-19

### Added
- Added an experimental fuzzing harness that runs plugins for an extended period of time to discover potential issues.
- Add parameter rescan checks to `state-reproducibility-*` tests.
- Add `render` extension support, call `render::set` while fuzzing.
- Add overlapping & wildcard event checks.
- Add out-of-bounds write checks for output/inplace buffers.

### Changed
- Bump MSRV to 1.95.0.
- Remove `features-standard` test (too strict).

### Fixed
- Allow calling host methods inside `clap_plugin::init`.
- Fix `clap_plugin::activate` cycle detection logic (thanks @edwloef!)

## [0.4.0] - 2026-03-28

### Added

- New tests: 
  - `features-standard`
  - `layout-audio-ports-activation`
  - `layout-audio-ports-config`
  - `layout-configurable-audio-ports`
  - `process-audio-basic-in-place`
  - `process-audio-double-in-place`
  - `process-audio-double-out-of-place`
  - `process-audio-denormals`
  - `process-sleep-constant-mask`
  - `process-sleep-process-status`
  - `process-varying-block-sizes`
  - `process-varying-sample-rates`
  - `process-random-block-sizes`
  - `process-reset-reactivate`
  - `param-fuzz-bounds`
  - `param-fuzz-sample-accurate`
  - `param-fuzz-modulation`
  - `param-set-events`
  - `param-set-no-cookies`
  - `param-default-values`
  - `state-invalid-random`
  - `state-reproducibility-binary` (other reproducibility tests have been relaxed to not check for exact binary state matches)
  - `transport-null`
  - `transport-fuzz`
  - `transport-fuzz-sample-accurate`
 
- Extra checks:
  - `ambisonic`/`surround` checks when querying audio port info.
  - Thread/state/extension checks for host callback functions.
  - More lenient param reproducibility checks that allow for some imprecision when comparing parameter values.
  - Object validity checks, now passing an invalid object pointer to a callback will catch it and report it as an error instead of causing undefined behavior in the validator. This has some performance impact but it is negligible. 
  - Implemented more host-side extensions and specific checks for each host-side extension callback.
  - Implemented infinite restart loop check in activate (similar to the infinite `request_callback` loop check for `on_main_thread`).
  - Check if `clap_audio_buffer` data is not modified by the plugin within the `clap_plugin::process` call. 

### Changed

- Update `clap-sys` to latest (CLAP 1.2.2)
- Having both the `CLAP_PARAM_IS_READONLY` flag and any of the
  `CLAP_PARAM_IS_AUTOMATABLE` or `CLAP_PARAM_IS_MODULATABLE` flags set now
  results in an error.
- The logic for which parameters can be randomized has changed. Previously all
  parameters marked as automatable could be changed. Now parameters marked as
  hidden or readonly are ignored instead, as non-automatable parameters can
  still be changed as the result of live user input.
- When doing out-of-process validation, the validator now also checks for timeouts in addition to crashes. 
If a plugin takes too long to respond during validation, the validator will kill the process and report a timeout error. The timeout duration is currently set to 45 seconds.
- Pretty printing of validation/list/scan results in non-JSON output modes has been improved.
- Changed log formatting to be prettier, plugin log messages are propagated to the validator's output via the `log` extension.
- Added `clap-validator.toml` config files for easier per-project test enabling/disabling.
- When running validation in-process, it is possible to turn on tracing, which emits a detailed Chrome-tracing compatible .json trace file that can be loaded into Chrome's tracing viewer or other compatible tools. This is especially useful for debugging test failures and crashes.

- Removed tests:
  - `state-reproducibility-flush` - replaced by `param-set-events`.
  - `state-reproducibility-null-cookies` - replaced by `param-set-no-cookies`.

### Fixed
  - Wrong state transition check on plugin instance destroy.
  - Output note events were queried as inputs.

## [0.3.2] - 2023-03-25

### Changed

- The preset discovery implementation has been updated for CLAP 1.1.8. Because
  this update changed the location URIs to a location kind and a value, the
  `clap-validator list presets` output format has also changed slightly.

### Fixed

- Fixed running tests out of process on macOS.
- The path passed to `clap_entry::init()` now points to the bundle on macOS,
  rather than to the DSO.
- The `--verbosity` option's value now propagated to child processes when tests
  are run out of process. Previously the default `debug` value would always be
  used regardless of the verbosity option set when running the validator.

## [0.3.1] - 2023-03-03

### Fixed

- Fixed an incorrect definition of the preset discovery soundpack struct for the
  preset discovery draft extension.

## [0.3.0] - 2023-02-08

### Added

- Added initial support for the CLAP 1.1.7's new preset discovery mechanism and
  preset load extension. This includes new tests that test a plugin's preset
  discovery factory and preset loading implementations, as well as a
  `clap-validator list presets` command to list presets for one, more, or all
  installed CLAP plugins.
- Tests are now run in parallel by default unless the `--in-process` option is
  used. This behavior can be disabled using the new `--no-parallel` option.
- Added a basic fuzzing test. This test generates 50 random parameter value
  permutations. The plugin succeeds the test if it can process five buffers of
  random audio and note events after setting those parameters without producing
  infinite or NaN values and without crashing.

  Future versions of CLAP validator will contain more variations on this test
  and a dedicated fuzzing subcommand for longer test runs.

- Added a test that makes sure all of the plugin's symbols resolve correctly
  when the library is loaded with `RTLD_NOW`. This test is only run on Unix-like
  platforms.
- Added a test that verifies that the descriptor stored on a `clap_plugin`
  object matches the one previously obtained from the factory.
- Added a test that calls `clap_plugin_state::load()` with an empty state and
  asserts the plugin returns `false`.
- Added missing thread safety checks in the state tests.
- Added a check to ensure that plugin factories don't contain duplicate plugin
  IDs.

### Changed

- The `features-categories` test now also accepts the CLAP 1.1.7 `note-detector`
  feature as a main category feature.
- There are now more checks to verify that mandatory descriptor fields are
  non-empty.
- `clap-validator list tests [--json]` now includes test descriptions.
- `clap-validator validate` now indents the wrapped output slightly less to make
  the output look a bit more consistent.
- The `--only-failed` validation option now also shows tests that resulted in a
  warning in addition to hard failures.
- Passing null pointers to any of clap validator's host callbacks where null
  pointers are not expected now results in a hard error instead of being handled
  gracefully. This indicates a bug in the plugin, and the previous behavior made
  it too easy to overlook.
- When a plugin supports text-to-value and/or value-to-text conversions for some
  but not all of its parameters, clap-validator now includes the names of the
  parameters and the failing inputs in the error message to help pinpoint the
  issue.
- All skip and error messages saying that a plugin doesn't support a certain
  extension or factory now always include the extension's or factory's ID. This
  is especially helpful for tests that use draft versions of extensions.
- The validator's `clap_host` structs now always contain the validator's
  version.
- The validator now asserts that the plugin is in the correct state before
  calling the plugin's functions in more places. This reduces the surface for
  potential bugs in the validator itself.
- Improved the consistency of the text wrapping and error message formatting in
  the non-JSON output modes.

### Fixed

- Fixed a typo in the error message when a plugin descriptor's name field is a
  null pointer.

## [0.2.0] - 2022-01-09

### Added

- There's a new command for listing the available tests available through
  `clap-validator list tests`.

### Changed

- The test verifying that the plugin can be scanned in under 100 milliseconds no
  longer emits a fatal error on failure and now emits warning instead.
- The `clap-validator list` command to print a list of installed plugins has
  been changed to `clap-validator list plugins`.

## [0.1.0] - 2022-12-12

### Added

- First tagged version after moving to the `free-audio` organization on GitHub.
