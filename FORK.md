# Handy with a language-cycling shortcut (fork)

This fork of [Handy](https://github.com/cjpais/Handy) adds one keyboard shortcut. Each press switches the language that Handy dictates in to the next of your preferred languages, and wraps around at the end of the list.

With English and Romanian as preferred languages, each press goes English → Romanian → English. With three languages, it steps through all three in order.

| Platform | Default shortcut |
| -------- | ---------------- |
| Windows  | Ctrl+Shift+Pause |
| macOS    | Ctrl+Option+Shift+L |
| Linux    | Ctrl+Alt+Shift+L |

You can change the shortcut in **Settings → General → Languages → Cycle Language Shortcut**, just below Preferred Languages. The languages it cycles through are the ones listed in Preferred Languages, in that order.

How it behaves:

- **Auto is never part of the cycle.** If the language is set to Auto, the first press picks your first preferred language.
- **Languages the current model can't recognise are skipped**, the same way the tray's language menu filters them. With a model that has no language choice (an English-only model), the shortcut does nothing.
- **It does nothing while you are recording or transcribing**, so a recording is never transcribed in a language switched partway through it.
- **A small pill shows the new language** (for example "Romanian") for about 1.5 seconds, where the recording overlay normally appears. If the overlay is turned off in settings, nothing pops up and only the tray menu changes.
- **Ctrl+Pause is also Ctrl+Break on Windows.** Handy blocks the combo once it is registered, so a terminal or other focused app never receives it.

## Install

1. Download `Handy_0.10.3_x64-setup.exe` from the [latest release](https://github.com/sudosv/Handy/releases/latest). Only a Windows x64 installer is published.
2. Quit Handy from the tray if it is running, then run the installer. It installs over the official Handy. Your settings, downloaded models and history stay, because they live in `%APPDATA%\com.pais.handy` and not next to the program.
3. The installer isn't code-signed, so Windows SmartScreen warns on first run. Choose **More info**, then **Run anyway**.

### Updates

This fork has no automatic updates. The built-in updater still checks the official Handy releases. If you accept an official update, it replaces this build and the shortcut is gone. Turn off update checks in Handy's settings, or block them for good:

```powershell
[Environment]::SetEnvironmentVariable('HANDY_DISABLE_UPDATER','1','User')
```

A newer upstream version reaches this fork only as a new release here, which you install the same way.

To build it yourself, see [FORK-MAINTAINING.md](FORK-MAINTAINING.md).
