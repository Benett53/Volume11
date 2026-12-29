# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## 0.5.0 — 2026-12-29

### Added
- Copy saved levels from another output device. Replacing matching entries
  and copying master volume are optional.
- Light theme alongside dark and true black.

### Changed
- Increased contrast for controls and labels. Volume fields show percentages.
- Debug and test builds use their own names (`volume11-dev`) for configuration,
  running-instance slot and autostart, do not update themselves, and only read
  volumes unless `VOLUME11_REAL_AUDIO=1` is set. Release builds are unchanged.

### Fixed
- Switching outputs clears temporary volume overrides from the previous device.
- An unreadable or malformed configuration now stops startup with an error
  and stays untouched.
- Linux: Apply and device changes now use saved Windows executable names
  when a native level is missing.

## 0.4.3 — 2026-12-13

### Fixed
- When the window or the graphics output could not be set up, Volume11 ended
  without any message and with a success exit code. It now shows the error, as a
  notification on Linux and a message box on Windows, and exits with code 1.

## 0.4.2 — 2026-12-13

### Fixed
- Linux: a level changed outside Volume11, such as with the volume slider in
  Spotify, becomes the saved level of that program instead of being replaced
  by the old one at the next start or device switch.
- Linux: moving the slider inside a program during the first 5 seconds after
  its start no longer snaps back.

## 0.4.1 — 2026-11-17

### Security
- Linux: the updater downloaded into a folder with a fixed name in the shared
  temporary directory. Another local user could prepare that folder and swap
  the file between the checksum check and the installation. The folder is now
  created anew for each update, with an unpredictable name and for this user
  only.

### Fixed
- Linux: a program updated by the package manager while running (reported as
  `zen-bin (deleted)`, `electron (deleted)`) kept its saved level instead of
  being treated as a new program.
- Linux: a level a program or WirePlumber sets right after the program starts
  no longer replaces the saved one; the saved level is held for 5 seconds.
- Linux: changes made outside Volume11 shortly after Volume11 changed the same
  stream were ignored, so the mixer could show a level the stream did not have.

## 0.4.0 — 2026-11-09

### Added
- Linux support: PipeWire or PulseAudio, tray icon via StatusNotifierItem,
  autostart through `~/.config/autostart`, updates from the settings.
- Release archive `volume11-linux-x86_64.tar.gz` with install and uninstall
  scripts.
- A level saved under `<name>.exe` applies to `<name>` when it has no level of
  its own, so a configuration copied from Windows keeps working.

### Fixed
- Files downloaded by an update are removed on the next start.

## 0.3.0 — 2026-10-27

### Added
- Updates from the settings: current version, "Check for updates" and
  "Download and install". A small dot on the settings button shows when a new
  version is out; there are no pop-ups.
- Automatic check at most once a day, switchable in the settings.
- Releases carry `SHA256SUMS` and a minisign signature. The updater installs a
  file only if both checks pass.

## 0.2.1 — 2026-10-04

### Changed
- New icon.
- One row per program. All of a program's audio sessions share its level, and
  a second session that opens later is brought to that level.

### Fixed
- While hidden, the window kept waking itself, using about 0.6 % of a CPU core
  doing nothing. Idle use is now zero.
- A second audio session from the same process was never controlled, and with
  several processes of one program a slider could move a different session
  than the one shown.
- A failed device switch, or briefly having no playback device, replaced the
  mixer with an error until the program was restarted. It is now a notice that
  clears once audio is back.
- Starting with no playback device left the program without audio control
  until restarted. It now waits for a device to appear.

## 0.2.0 — 2026-09-24

### Added
- Output device switcher: click the device name above the mixer. Each device
  keeps its own saved levels, and switching applies that device's set.

### Changed
- Configuration format 2 stores levels per device. Levels saved by 0.1.0 move
  to the device in use at the first start.

### Fixed
- An autostart entry pointing at a deleted copy of Volume11 is repointed at the
  running one. The installer also adopts an existing entry.
- Program names read from an executable's version resource could end in
  garbage, e.g. "Spotify8?FileV".

## 0.1.0 — 2026-09-21

First release.

- Per-application volume, stored by executable name and re-applied when a
  program starts playing
- Follows the default output device, event driven rather than polled
- Tray icon with mixer and settings; closing the window keeps it running
- Autostart, switchable from Task Manager
- True-black theme with seven accents, application icons read from the
  executables
- Installer with update and uninstall paths; the plain executable is attached
  for a portable copy
