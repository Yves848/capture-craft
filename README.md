# Capture-Craft

**English** · [Français](README.fr.md)

Take a screenshot, annotate it right where it is, hide what is private, and paste it.
Capture-Craft is a free, open-source tool for macOS, Windows, and Linux with Hyprland.

[Download](https://github.com/Yves848/capture-craft/releases/latest) ·
[Full user guide](https://capture-craft.yg-devworks.com/en/guide/) ·
[Watch the demo (49 s)](docs/presentation/presentation.en.mp4)

![A region of a frozen web page being annotated: two values are masked, an arrow points to an error, a bubble says “Check this card”, and the tools sit just below the region](docs/images/annotate-in-place.png)

- **Annotate in place.** The screen freezes, you draw a region, and the tools appear next to it.
- **Hide for good.** Mosaic and solid masks remove the pixels from the image you share.
- **Find it again.** Every capture goes to a folder on your machine, searchable by app, window,
  date and the text inside the image.
- **Change your mind.** Reopen a capture later: its annotations can still be edited.
- **Copy text.** Draw around text, or a QR code, to get its content on the clipboard.
- **Stay local.** No account and no cloud.

## Install

Get the file for your system from the
[latest release](https://github.com/Yves848/capture-craft/releases/latest).

| System | File | First launch |
|---|---|---|
| macOS 14 or later, Apple silicon | `…-macos-arm64.dmg` | Drag the app to Applications, then open it. It is signed and notarized. |
| Windows 11, x64 | `…-windows-x64-portable.zip` | Extract it and run `capture-craft.exe`. The app isn't signed, so Windows shows a warning: click **More info**, then **Run anyway**. |
| Linux, x86_64 | `…-linux-x86_64.tar.gz` | Extract it and run `bin/capture-craft`. |

On Linux, screen capture needs Hyprland and `grim`, and reading text needs `tesseract`. On other
desktops, the editor, the library and the command line still work.

Capture-Craft checks for a new version once a day and installs it. You can make it ask first, or
turn this off, in **Settings**.

## Quick guide

### 1. Free the shortcut

Capture-Craft stays in the menu bar or the notification area and waits for one shortcut:
<kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>4</kbd> on macOS, <kbd>Print Screen</kbd> on Windows and Linux.
Your system probably uses it already.

- **macOS:** in *System Settings › Keyboard › Keyboard Shortcuts… › Screenshots*, untick
  “Save picture of selected area as a file”. On the first capture, macOS also asks for the
  *Screen & System Audio Recording* permission. Grant it, then restart Capture-Craft.
- **Windows:** in *Settings › Accessibility › Keyboard*, turn off “Use the Print screen key to
  open screen capture”.
- **Omarchy:** add `hl.unbind("PRINT")` at the end of `~/.config/hypr/bindings.lua`.

The welcome window tells you whether the shortcut is free.

### 2. Take your first screenshot

1. Press the shortcut. Every screen freezes.
2. Draw a region around what you want to show.
3. Annotate it. Press <kbd>F</kbd> for an arrow, for example, and drag towards the detail.
4. Press <kbd>Enter</kbd>. The image is copied and added to your library.
5. Paste it into your message, ticket or document.

<kbd>Esc</kbd> closes without keeping anything. <kbd>⌘</kbd> <kbd>S</kbd> or <kbd>Ctrl</kbd>
<kbd>S</kbd> files the capture without copying it. <kbd>⌘</kbd> <kbd>P</kbd> or <kbd>Ctrl</kbd>
<kbd>P</kbd> also pins it on the screen, above your other windows.

### 3. Capture something other than a region

Press one of these keys while the screen is frozen, before you draw:

| Key | What it does |
|---|---|
| <kbd>W</kbd> | Capture a window |
| <kbd>F</kbd> | Capture a whole screen |
| <kbd>T</kbd> | Copy the text or QR code in the region you draw |
| <kbd>D</kbd> | Capture a scrolling page |
| <kbd>Z</kbd> | Capture several regions at once |
| <kbd>G</kbd> | Record a region as an animated GIF |
| <kbd>V</kbd> | Record a region as a video, with the desktop sound if you want it |
| <kbd>M</kbd> | Measure distances on the screen |
| <kbd>L</kbd> | Reuse the last region |
| <kbd>C</kbd> | Copy the colour under the pointer |

### 4. Pick a tool

Once the region is drawn, and in the editor too, each tool has one letter:

| Key | Tool | Key | Tool |
|---|---|---|---|
| <kbd>V</kbd> | Select and move | <kbd>D</kbd> | Speech bubble |
| <kbd>F</kbd> | Arrow | <kbd>N</kbd> | Numbered step |
| <kbd>L</kbd> | Line | <kbd>M</kbd> | Mask |
| <kbd>R</kbd> | Rectangle | <kbd>P</kbd> | Spotlight |
| <kbd>E</kbd> | Ellipse | <kbd>G</kbd> | Magnifier |
| <kbd>C</kbd> | Pencil | <kbd>I</kbd> | Stamp |
| <kbd>S</kbd> | Highlighter | <kbd>B</kbd> | Frame |
| <kbd>T</kbd> | Text | <kbd>X</kbd> | Crop |

<kbd>⌘</kbd> <kbd>Z</kbd> or <kbd>Ctrl</kbd> <kbd>Z</kbd> undoes the last change.

### 5. Hide private information

Press <kbd>M</kbd> and cover the text you want to hide. Use **mosaic** or **solid fill**: the image
you copy or share no longer contains what was underneath. **Pixelation** keeps the look of the
area, and a short text can be recovered from it, so don't use it for a password or an address.

The original stays on your machine, unmasked, so that you can edit the capture later. Share the
image, not the library folder.

### 6. Edit a capture later

![The Capture-Craft editor: the library on the left, the tools at the top, and a log annotated with numbered steps, bubbles and masks](site/actifs/images/captures/editeur-en.png)

Double-click a capture in the library to open it in the editor. Move, change or remove the
annotations, then press <kbd>⌘</kbd> <kbd>C</kbd> or <kbd>Ctrl</kbd> <kbd>C</kbd> to copy the
result, <kbd>⌘</kbd> <kbd>S</kbd> or <kbd>Ctrl</kbd> <kbd>S</kbd> to save it, and
<kbd>⌘</kbd> <kbd>E</kbd> or <kbd>Ctrl</kbd> <kbd>E</kbd> to export it.

### 7. Find a capture

![The library: captures grouped by month, with projects on the left and a search field at the top](site/actifs/images/captures/bibliotheque-en.png)

Open the library from the icon's menu and press <kbd>⌘</kbd> <kbd>F</kbd> or <kbd>Ctrl</kbd>
<kbd>F</kbd> to search. Your captures are ordinary PNG files, one folder per month:

```text
Pictures/Capture-Craft/
  2026-12/
    2026-12-02 14.31.40 Firefox.png
  .originaux/          originals and editable annotations (hidden)
```

### Go further

The [full user guide](https://capture-craft.yg-devworks.com/en/guide/) also covers step-by-step
guides, short GIF and MP4 demos, live presentation, image comparison, watermarks and presets.

## Command line

`ccraft` renders annotated documents without a window, for scripts and continuous integration. It
doesn't take screenshots. Its commands are French words:

```sh
ccraft nouveau capture.png                             # create capture.json for an image
ccraft rendre capture.json --sortie flattened.png      # render the annotated image
ccraft aide document                                   # describe the document format
```

It prints a JSON description of the result. Coding agents can drive it with the
[`capture-craft` skill](skills/capture-craft/SKILL.md): copy that folder to `~/.claude/skills/`
for Claude Code.

## Build from source

You need git and a [Rust](https://rustup.rs) toolchain that supports the 2024 edition. On a Mac,
you also need Xcode's command line tools.

```sh
git clone https://github.com/Yves848/capture-craft.git
cd capture-craft
cargo build --release -p ccraft-app    # the app: target/release/capture-craft
cargo build --release -p ccraft        # the command line: target/release/ccraft
```

`sh scripts/verifier.sh` runs every check: tests, type checks for the other systems, and
dependency licences. The [French README](README.fr.md) describes the code layout, and the
[design decisions](docs/adr/README.md) are recorded in French too.

## Contributing

Capture-Craft is developed on [GitLab](https://gitlab.yg-devworks.com/yves/capture-craft), and the
GitHub repository is an automatic copy. Report a problem or suggest a change in the
[GitLab issues](https://gitlab.yg-devworks.com/yves/capture-craft/-/issues). A pull request can't
be merged on GitHub.

Unless you explicitly state otherwise, any contribution you intentionally submit for inclusion in
the project, as defined in the Apache 2.0 licence, is dual licensed as below, without any
additional terms or conditions. Dependencies under the GPL, AGPL or LGPL can't be accepted.

## Licence

Your choice of [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE).

The screenshots show fictional data. Capture-Craft is published by yg-devworks.
