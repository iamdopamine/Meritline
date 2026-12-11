# Meritline

**Every achievement matters.**

[![Download Meritline](https://img.shields.io/badge/Download-Meritline-107C10?style=for-the-badge&logo=github)](https://github.com/iamdopamine/Meritline/releases)
[![Releases](https://img.shields.io/badge/View-Releases-24292e?style=for-the-badge&logo=github)](https://github.com/iamdopamine/Meritline/releases)
[![Rust](https://img.shields.io/badge/Built%20with-Rust-orange?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/Code%20License-MIT-blue?style=for-the-badge)](LICENSE)
[![Follow on X](https://img.shields.io/badge/Follow-@IamDopamine__-000000?style=for-the-badge&logo=x&logoColor=white)](https://x.com/IamDopamine_)

A native, lightweight achievement overlay for unofficial GTA VI PC runtimes, designed to restore the console achievement experience on PC.

Meritline brings real-time achievement tracking, unlock notifications, automatic localization and customizable controls into a minimal, standalone plugin.

No external launcher. No additional application. Just play.

<img width="1849" height="1001" alt="image" src="https://github.com/user-attachments/assets/9cba3142-9176-4d1a-adc0-67b8790d3cc8" />

---

## What's New in v1.1

- Redesigned navigation with dedicated Achievements and Settings tabs.
- Controller and keyboard button prompts in the top navigation bar.
- Native, in-overlay settings menu.
- Six independently customizable controller and keyboard shortcuts.
- Optional Xbox Guide button integration.
- Xbox and PlayStation button prompt styles, with automatic switching between controller and keyboard prompts.
- Configurable achievement notifications, sound and volume, with an integrated notification preview.
- Adjustable overlay scale and opacity.
- Configurable automatic game pause.
- Unified game-language localization for achievements, settings and notifications.
- Automatic preference persistence without additional configuration files.
- Experimental input isolation on recognized runtime builds.

The v1.1 source is currently available on `main` (package version `1.1.0-preview.10`). Precompiled binaries are distributed through the [Releases](https://github.com/iamdopamine/Meritline/releases) page. Native PlayStation controller support and broader input isolation compatibility are still in development.

## Features

### Native Achievement Tracking

- Real-time achievement detection.
- Automatic recovery of previously unlocked achievements when the game resends their progress.
- Partial achievement progress tracking.
- 54 tracked achievements and 1,000 local Gamerscore.
- Persistent local achievement storage.
- Offline functionality.

### Minimalist Interface

- Clean, full-height sidebar with compact achievement entries.
- Achievement artwork, descriptions and progress indicators.
- Minimal unlock notifications and achievement notification sound.
- Smooth, subtle transitions.
- Top navigation bar with trophy and settings icons.
- Button prompts that reflect the configured navigation shortcuts.
- Themes as plain-text files that you can edit and share.

### Native Settings

All preferences can be changed directly inside Meritline using a controller, keyboard or mouse.

| Category | Options |
|---|---|
| Controls | Open/close shortcuts, Achievements and Settings navigation shortcuts, Xbox/PlayStation prompt style, optional controller opening shortcut. |
| Notifications | Unlock alerts, sound, volume, position, duration and test notification. |
| Interface | Overlay scale and opacity, panel side, theme and a shortcut to the themes folder. |
| Gameplay | Automatic game pause. |

Select a shortcut, press the desired supported key or controller button combination, and release it to save. Conflicting or reserved shortcuts are rejected. Preferences can be restored independently in each category without resetting achievements.

Settings are stored automatically in the current user's Windows Registry (`HKEY_CURRENT_USER\Software\Meritline`). No `.ini`, `.json` or external configuration application is required.

**Notification position** puts unlock notifications in one of the four corners of the game window. If the panel is open on the same side, the notification shows next to the panel. **Panel side** docks the panel to the left or right edge of the game window.

### Controller Integration

The Xbox Guide button opens the overlay by default. This shortcut can be changed or disabled while keyboard access remains available.

Meritline automatically switches between keyboard and controller button prompts according to the most recent UI input. PlayStation-style prompts can be selected manually for controllers exposed through XInput.

The game can pause automatically while the overlay is open and resume when it is closed, on supported configurations. Meritline attempts to preserve an existing game pause rather than resume it automatically.

## Localization

Meritline v1.1 follows the language saved by the game, not the Windows language or the runtime's F10 menu language. Achievement names, descriptions, settings and notification text share the same locale.

| Language | Achievement catalog | Interface catalog |
|---|---|---|
| English | Included | Included |
| Portuguese (Brazil) | Included | Included |
| Portuguese (Portugal) | Included | Included |
| Spanish | Included | Included |
| French | Included | Included |
| German | Included | Included |
| Italian | Included | Included |
| Russian | Included | Included |
| Polish | Included | Included |
| Korean | Included | Included |
| Simplified Chinese | Included | Included |
| Traditional Chinese | Included | Included |
| Japanese | Included | Included |
| Turkish | Included | Included |

To change the overlay language, select your preferred language in the game's settings and apply the changes. Meritline periodically checks the saved game profile. If the game has not saved the preference, restart the game. English is used until a supported language is detected.

Unlocked achievements, Gamerscore and progress remain unchanged when switching languages.

Automatic game-language detection has been validated for English and Brazilian Portuguese. Other language mappings and translations require further in-game validation.

## Installation

### Precompiled Release

[![Download Achievements.dll](https://img.shields.io/badge/Download-Achievements.dll-107C10?style=for-the-badge&logo=github)](https://github.com/iamdopamine/Meritline/releases)

1. Download `Achievements.dll` from the desired [release](https://github.com/iamdopamine/Meritline/releases).
2. Make sure your compatible runtime is installed and configured.
3. Close the game and place the DLL inside the runtime's `mods` directory, replacing any previous Meritline DLL.
4. Launch the game normally.

```text
Runtime/
├── bin/
├── cache/
├── data/
└── mods/
    └── Achievements.dll
```

No additional installer, compilation or external application is required when using a precompiled release. The plugin is loaded automatically by the runtime.

## Building from Source

The source code is publicly available for transparency, community contributions, security review and independent compilation.

### Requirements

- Windows 10 or Windows 11 (64-bit).
- [Git](https://git-scm.com/downloads).
- [Rust](https://rustup.rs/) stable toolchain.
- [Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the Desktop development with C++ workload and Windows SDK.

### Clone the Repository

Open PowerShell and run:

```powershell
git clone https://github.com/iamdopamine/Meritline.git
cd Meritline
```

### Configure the Rust Toolchain

```powershell
rustup update stable
rustup default stable
rustup target add x86_64-pc-windows-msvc
```

### Compile

```powershell
cargo build --locked --release --target x86_64-pc-windows-msvc --lib
```

Once compilation completes successfully, the DLL will be available at:

```text
target\x86_64-pc-windows-msvc\release\achievements.dll
```

Copy the generated DLL into your runtime's `mods` directory as `Achievements.dll`. Make sure the game is closed before replacing an existing DLL.

No custom build script is required. Achievement artwork, localization catalogs and button prompt resources are embedded in the DLL at build time.

### Running Tests

```powershell
cargo test --locked --target x86_64-pc-windows-msvc --lib
```

### Source Code Transparency

Users are encouraged to inspect the implementation, report issues and compile their own binaries. Independent builds may differ from the published DLL due to compiler versions, source revisions and build environments.

## Controls

The following are the default controls for v1.1. Opening and top navigation shortcuts can be customized in Settings.

| Action | Xbox / XInput | Keyboard |
|---|---|---|
| Open / close overlay | Xbox Guide | Ctrl + Shift + F8 |
| Open Achievements | LB | Q |
| Open Settings | RB | E |
| Previous achievement page | D-Pad Left / Up | Page Up / Left / Up |
| Next achievement page | D-Pad Right / Down | Page Down / Right / Down |
| Navigate settings | D-Pad Up / Down | Up / Down |
| Adjust a setting | D-Pad Left / Right | Left / Right |
| Select | A | Enter |
| Go back in Settings | B | Backspace |
| Close from Achievements | B | Configured opening shortcut |

Mouse users can click the trophy and settings tabs and interact directly with settings rows. The top navigation shortcuts work from within settings categories as well.

### PlayStation Button Prompts

PlayStation-style prompts display the corresponding buttons (such as L1/R1 and Cross/Circle) for controllers mapped to XInput by compatible software. Select the PlayStation prompt style under **Settings → Controls**. Native DualSense and DualShock support, including direct PS button detection, is not yet implemented.

### Notification Preview and Recovery

| Shortcut | Action |
|---|---|
| Ctrl + Shift + Alt + T | Preview unlock notification |
| Ctrl + Shift + Alt + F8 | Open Settings using the reserved recovery shortcut |

A notification can also be previewed under **Settings → Notifications → Test notification**. Preview notifications do not modify achievement progress or Gamerscore.

## Xbox Game Bar

Windows may open Xbox Game Bar when the Xbox Guide button is pressed. To avoid this conflict, disable the controller shortcut under **Windows Settings → Gaming → Game Bar**, or change/disable the controller opening shortcut in Meritline.

Meritline does not require Xbox Game Bar to be uninstalled.

## Save Data and Runtime Updates

Meritline captures achievement events directly from the game. Previously unlocked achievements can be recovered when loading an existing save if the game resends their progress.

Achievement progress is stored locally, outside the runtime installation directory:

```text
%LOCALAPPDATA%\victory\Achievements
```

When switching between compatible runtime builds, preserve your existing saves and local achievement data and place the DLL inside the new runtime's `mods` folder. There is no need to start a new game.

## Themes

A theme sets the colors, gradients, fonts and corner radii of the panel, the settings pages and the unlock notification.
Each theme is a plain-text `.ini` file, so you can share a theme as one file.

Meritline includes three themes:

| Theme | File | Description |
|---|---|---|
| Dusk | [`themes/dusk.ini`](themes/dusk.ini) | The default theme, built into the DLL. Purple-to-magenta gradient, pink accents, condensed uppercase headings and light selected rows. |
| Classic | [`themes/classic.ini`](themes/classic.ini) | The dark gray and green look of Meritline before themes. |
| Midnight | [`themes/midnight.ini`](themes/midnight.ini) | A console-style look: charcoal surfaces, white text and progress, rounded white selection and a rounded notification. |

Dusk uses the Bahnschrift Condensed font for headings.
If that font is not installed, Meritline uses Roboto Condensed or Liberation Sans Narrow, then Segoe UI.

### Opening the Themes Folder

Select **Settings → Interface → Open themes folder**.
Meritline opens `%LOCALAPPDATA%\victory\Achievements\themes` in File Explorer.
If the folder does not exist, Meritline creates it.
If the folder contains no theme files, Meritline adds `classic.ini` and `midnight.ini` to it.
Meritline does not overwrite a file.

If the folder does not open, the row shows **Could not open the themes folder**, and `achievements.log` records the cause.
Under Wine or Proton, the folder opens in the Wine file browser.

### Importing a Theme

1. Copy the theme file into the themes folder.
2. In game, open **Settings → Interface → Theme**.
3. Press Left or Right until the theme shows.

**Theme** steps through the built-in Dusk theme, then each file in the `themes` folder in name order.
Meritline saves the selection with the other preferences.
**Restore defaults** on the Interface page selects the built-in theme again.

### Editing a Theme

To start a new theme, copy `classic.ini` or `midnight.ini` in the themes folder to a new file name, then select the new file.
Edit the active theme file and save it.
Meritline reloads the file about 1 second later, while the game runs.

A theme file does not need to contain all keys.
Each key that is not in the file keeps its value from the built-in theme:

```ini
[theme]
name = Blue Dusk

[panel]
accent = #3a7bd5
```

Meritline ignores unknown keys and values that are not valid.
For each one, it writes a warning with the line number to `%LOCALAPPDATA%\victory\Achievements\achievements.log`.

All keys, each with a comment, are in [`themes/dusk.ini`](themes/dusk.ini).
The `classic.ini` and `midnight.ini` files that Meritline adds to the themes folder also contain all keys and comments.
The values use these formats:

| Value | Format |
|---|---|
| Color | `#RRGGBB`, or `#RRGGBBAA` where `AA` is the opacity (`ff` is solid). `#RGB` and `#RGBA` also work. `none` hides the element. |
| `background`, `selection` | One color, or two colors separated by a comma for a gradient. |
| `gradient_angle`, `selection_angle` | Degrees, as in CSS: `0` is bottom to top, `90` is left to right, `180` is top to bottom. |
| Font `face` | Up to 4 font names, separated by commas. Meritline uses the first installed font. If none is installed, Meritline uses the first installed font of Segoe UI, Noto Sans, Selawik, Open Sans, Arial, Liberation Sans and DejaVu Sans. Wine and Proton do not include Segoe UI, and Proton replaces it with Times New Roman. Meritline reads the name in the font file, so it skips that replacement. |
| Font `weight`, `scale`, `uppercase` | `100` to `900` (`400` is regular, `700` is bold), a size multiplier from `0.5` to `2`, and `yes` or `no`. |
| Radius | Pixels at 1080p, from `0` to `64`. A `selection_radius` of half the row height or more gives a pill shape. |

A comment starts with `#` or `;` at the start of a line, or with `;` after a value.
Meritline does not read theme files that are larger than 64 KiB.

### Previewing a Theme Outside the Game

If you build from source, the `render` example draws the panel pages, the settings pages and the notification as BMP files:

```powershell
cargo run --locked --target x86_64-pc-windows-msvc --example render -- "$env:TEMP\meritline-preview" themes\classic.ini
```

Without a theme file, the example uses the built-in theme.

## Compatibility

Meritline is designed for compatible Windows x64 runtimes with native plugin-loading support.

- Xbox Series S profile and AMD hardware tested with LARP AMD 4.6.1 during development.
- Xbox Series X profile and additional runtime versions require further testing.
- Xbox/XInput controllers and keyboard/mouse navigation.
- PlayStation-style prompts for XInput-mapped controllers; native PlayStation input remains planned.
- Automatic pause depends on a recognized game state and compatible runtime behavior.
- Input isolation is experimental and is not installed on unrecognized hosts. Game input may still reach the game or its pause menu while the overlay is open.

The plugin includes compatibility checks intended to prevent unsupported hooks from being installed. Future runtime and game updates may require additional compatibility changes.

## Performance

Meritline is designed to minimize its impact on gameplay.

- Native Rust implementation with no embedded browser or WebView.
- No external overlay application.
- Embedded, compressed controller and keyboard prompt resources.
- Cached prompt rendering and event-driven achievement tracking.
- Lightweight native rendering.

No significant performance impact was observed during initial testing; detailed benchmarks are pending. Meritline does not change graphics presets, shader caches, FSR settings or game save files.

## Privacy

Achievement progress and preferences are stored locally. Meritline does not require an external account or cloud service and does not synchronize achievements with Xbox Live. The source code is available for independent security review.

## Roadmap

- [x] Native achievement tracking and persistent offline progress
- [x] Previous achievement recovery
- [x] Minimalist sidebar and unlock notifications
- [x] Public source code and standalone DLL distribution
- [x] Xbox Guide integration and customizable shortcuts
- [x] Integrated settings menu and two-tab navigation
- [x] Xbox, PlayStation-style and keyboard button prompts
- [x] Notification preview and interface customization
- [x] Theme files
- [x] Unified game-language interface and achievement localization
- [x] Experimental automatic game pause
- [ ] Reliable game input isolation across supported runtimes
- [ ] Native DualSense and DualShock support
- [ ] Full language mapping validation
- [ ] Additional runtime compatibility testing
- [ ] Detailed performance benchmarks

## License and Credits

The underlying source code is licensed under the MIT License. See [LICENSE](LICENSE) for details.

Achievement names and conditions were based on community-maintained GTA Wiki content licensed under CC BY-SA 3.0. Achievement artwork belongs to its respective copyright holders and is not covered by the MIT License.

Button prompt artwork is based on the following Figma Community resources:

- [Controller Prompts](https://www.figma.com/design/wOx2bzKtjdtztF5PVZRhxp/Controller-Prompts--Community-)
- [Xbox Controller Icons Free](https://www.figma.com/design/rgUEsC6dYFyaiwCaeR751y/Xbox-Controller-Icons-Free--Community-)
- [PlayStation Controller Icons](https://www.figma.com/design/NWtUGHh6dmepBMCRAgvrRz/PlayStation-Controller-Icons--Community-)

Third-party graphical assets are subject to their respective terms and are not automatically covered by the project's MIT code license.

Special thanks to the runtime developers and the community for their research, testing and feedback.

## Disclaimer

Meritline is an unofficial community project. It is not affiliated with, endorsed by, or sponsored by Microsoft, Xbox, Sony, PlayStation, Rockstar Games or Take-Two Interactive.

Achievements are tracked locally and do not grant official Xbox Gamerscore. Users are responsible for ensuring that their use of this software complies with applicable licenses and terms.

## Support the Project

If you enjoy Meritline, consider leaving a star on GitHub. Bug reports, feedback and contributions are welcome through [Issues](https://github.com/iamdopamine/Meritline/issues) and [Pull Requests](https://github.com/iamdopamine/Meritline/pulls).

---

**Meritline. Every achievement matters.**
