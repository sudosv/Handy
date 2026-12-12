# Maintaining the fork

Notes for building, syncing and releasing this fork. What it does and how to install it are in [FORK.md](FORK.md).

## Upgrading from an earlier build of this fork

Handy only adds a default shortcut when the binding is missing from your settings. It never changes an existing binding. If an earlier build saved a different default (Ctrl+Alt+Shift+L), you have two options:

- Set the new combo in the settings row.
- Quit Handy and remove the binding, so the next start adds it again with the current default:

```powershell
$f="$env:APPDATA\com.pais.handy\settings_store.json"; Copy-Item $f "$f.bak"; $j=Get-Content $f -Raw | ConvertFrom-Json; $j.settings.bindings.PSObject.Properties.Remove('cycle_language'); [IO.File]::WriteAllText($f, ($j | ConvertTo-Json -Depth 100))
```

## Where the change lives

The code change is a single commit on top of upstream, on the `cycle-language` branch.

| File | What it does |
| ---- | ------------ |
| `src-tauri/src/language_cycle.rs` | All the logic: picking the next language, the idle and model checks, saving the choice. Also has unit tests. |
| `src-tauri/src/actions.rs` | `CycleLanguageAction`, registered as `cycle_language` in the action map. |
| `src-tauri/src/settings.rs` | The default binding for each platform. |
| `src-tauri/src/overlay.rs` | `show_overlay_language`, which shows the pill and then fades it. |
| `src-tauri/src/lib.rs` | Declares the module. |
| `src/overlay/RecordingOverlay.tsx`, `.css` | The `language` overlay state that shows the language name. |
| `src/components/settings/general/GeneralSettings.tsx` | The settings row. |
| `src/i18n/locales/*/translation.json` | Label and description for the shortcut in all 29 UI languages. |

Most of the logic sits in its own module, so syncing with upstream usually conflicts only in the small hooks listed above, if anywhere.

## Building

The prerequisites are the same as upstream's [BUILD.md](BUILD.md). On Windows that means:

- Visual Studio 2022 Build Tools with the "Desktop development with C++" workload
- CMake, the Vulkan SDK, Rust and Bun

```powershell
winget install Kitware.CMake KhronosGroup.VulkanSDK Oven-sh.Bun Rustlang.Rustup
```

For development:

```powershell
bun install; bun run tauri dev
```

Upstream's release config signs the installer with the maintainer's Azure code-signing tool and creates updater files with the maintainer's private key. A local build has neither, so turn both off with a local config file. `*.local.*` is gitignored, so you have to create it once:

```powershell
Set-Content src-tauri\tauri.local.conf.json '{"bundle":{"createUpdaterArtifacts":false,"windows":{"signCommand":null}}}'
```

```powershell
bun run tauri build --bundles nsis --config src-tauri/tauri.local.conf.json
```

The installer lands in `src-tauri\target\release\bundle\nsis\`. The first build takes 15–30 minutes, because it compiles the speech engine and its Vulkan shaders. Later builds take a few minutes.

Checks to run before committing:

```powershell
bun run lint; bun run check:translations; cd src-tauri; cargo fmt -- --check; cargo test --lib language_cycle; cd ..
```

## Syncing with upstream

```powershell
git remote add upstream https://github.com/cjpais/Handy.git
```

```powershell
git fetch upstream --tags; git switch cycle-language; git rebase upstream/main
```

If the rebase stops on a conflict, it will be in one of the files in the table above. A new upstream translation key can also make `check:translations` fail until the key is added. After the rebase, rebuild, then push with `git push --force-with-lease`.

## Releasing

Release tags follow the pattern `v<upstream version>-cycle.<n>`, for example `v0.10.3-cycle.1`. Increase `n` for fork-only changes and reset it to 1 when the upstream version changes. The app's own version (`src-tauri/tauri.conf.json`) stays at the upstream number.

```powershell
gh release create v0.10.3-cycle.1 "src-tauri/target/release/bundle/nsis/Handy_0.10.3_x64-setup.exe" --repo sudosv/Handy --target cycle-language --title "Handy 0.10.3 + Cycle Language shortcut" --notes "Upstream Handy 0.10.3 plus the Cycle Language shortcut (Ctrl+Shift+Pause on Windows). Installs over the official app and keeps settings and models. Not code-signed: SmartScreen > More info > Run anyway. See FORK.md on the cycle-language branch."
```
