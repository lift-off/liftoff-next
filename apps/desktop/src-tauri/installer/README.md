# Installer images

| File | Use |
|---|---|
| `dmg-background.svg` | Source of the window of the DMG, 660 × 430 points. The positions of the icons are also in `tools/release/dmg_settings.py` |
| `windows-sidebar.svg` | Source of the first and last page of the Windows setup, 164 × 314 px |
| `windows-header.svg` | Source of the header of the other pages, 150 × 57 px |

The PNG and BMP files are rendered from the SVG files with the font Inter. After a change to an SVG, render them again. The setup needs 24-bit BMP.

macOS writes the names below the icons in black or in white, depending on the appearance. The blue behind them must suit both.
