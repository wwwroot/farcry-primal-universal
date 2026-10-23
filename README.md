# Far Cry Primal Universal

A lightweight native proxy mod for *Far Cry Primal* that restores the minimap HUD, compass navigation, and menu toggle options in Survivor Mode, while optionally skipping startup splash screens.

Compatible with Steam, Ubisoft Connect, and Epic Games Store releases.

---

## Features

- **Survivor Minimap Restoration**: Restores the minimap HUD and compass navigation in Survivor Mode without modifying survivor gameplay mechanics (stamina, cold, and wildlife lethality remain untouched).
- **Interface Menu Toggle**: Restores the Minimap (ON / OFF) setting under `OPTIONS -> INTERFACE`.
- **Survivor Skills Unlock**: Unlocks gated skill progression in Survivor Mode, including the "Show Plants" tracking skill.
- **Fast Startup**: Skips the Ubisoft logo, warning screens (Epilepsy / AutoSave), and the introductory Far Cry Primal logo movie.
- **Configurable**: Every feature can be toggled independently via `farcryp_universal.ini`.
- **Non-Destructive**: Implemented via in-memory patching through a proxy DLL. Does not modify original game archives (`patch.dat` / `patch.fat`) or the game executable.

For detailed technical notes on the engine hooks and memory offsets, see [ARCHITECTURE.md](ARCHITECTURE.md).

---

## Installation

1. Download the latest release (`FarCryPrimal_Universal_v1.0.1.zip`).
2. Extract `version.dll` and `farcryp_universal.ini` into your game's `bin` directory:
   - **Steam**: `<SteamLibrary>\steamapps\common\Far Cry Primal\bin\`
   - **Ubisoft Connect**: `<Ubisoft>\games\Far Cry Primal\bin\`
3. Launch the game normally through Steam or Ubisoft Connect.

### Uninstallation

Delete `version.dll`, `farcryp_universal.ini`, and `farcryp_universal.log` from the `bin` directory.

---

## Configuration (`farcryp_universal.ini`)

The configuration file is loaded on startup. If missing, it will be automatically generated with default settings:

```ini
[Features]
; Restore Minimap HUD and compass navigation in Survivor Mode (true / false)
EnableSurvivorMinimap = true

; Restore Minimap toggle option (ON / OFF) under OPTIONS -> INTERFACE (true / false)
EnableMinimapMenuToggle = true

; Unlock restricted Survivor Mode skills (including 'Show Plants' on minimap) (true / false)
UnlockSurvivorSkills = true

; Skip unskippable Ubisoft Logo and startup warning screens (Epilepsy & AutoSave) (true / false)
SkipIntroScreens = true

; Skip Far Cry Primal short logo movie on game boot (true / false)
SkipPrimalLogo = true
```

---

## Building from Source

### Prerequisites

- [Rust](https://www.rust-lang.org/) (MSVC toolchain: `x86_64-pc-windows-msvc`)
- Visual Studio C++ Build Tools or Windows SDK (for `rc.exe`)

### Build

```bash
cargo build --release
```

The compiled binary will be located at `target/release/version.dll`.

---

## Repository Structure

```text
farcryp-universal/
├── ARCHITECTURE.md          # Engine reverse engineering and patch documentation
├── Cargo.toml               # Rust build configuration
├── module.def               # Export definition for version.dll proxying
├── build.rs                 # Build script for resources and DEF linker args
├── resource.rc              # Windows PE version resource
├── src/
│   ├── lib.rs               # DllMain, logging, and memory patch orchestrator
│   ├── config.rs            # INI configuration loader
│   └── proxy.rs             # version.dll API forwarders
└── release/
    ├── version.dll          # Standalone release binary
    ├── farcryp_universal.ini# Default configuration file
    └── FarCryPrimal_Universal_v1.0.1.zip
```

---

## License

This project is licensed under the [MIT License](LICENSE).