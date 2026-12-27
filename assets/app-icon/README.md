# App icon

A glider lifts off from two dimension lines that form an L.

| File | Use |
|---|---|
| `liftoff.svg` | Source, from 48 px |
| `liftoff-small.svg` | Source up to 40 px: no grid, thicker lines |
| `liftoff-128.png` | README |
| `ios/icon-1024.png` | iOS, square without transparency. The system rounds the corners |
| `android/*.png` | Android adaptive icon, 432 px. `monochrome` is for themed icons |

The icons of the desktop app are in `apps/desktop/src-tauri/icons`. On macOS the shape has a margin, on Windows it fills the image.

The images are rendered from the SVG files. After a change to an SVG, render all of them again.
