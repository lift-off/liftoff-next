# Window of the DMG, for dmgbuild. build_macos.sh gives the paths.
# The positions must match apps/desktop/src-tauri/installer/dmg-background.svg.

app = defines["app"]  # noqa: F821

format = "UDZO"
compression_level = 9
# HFS+ changes the accents in file names, which breaks the signature of the app.
filesystem = "APFS"
files = [app]
symlinks = {"Applications": "/Applications"}
icon = defines["icon"]  # noqa: F821
background = defines["background"]  # noqa: F821

default_view = "icon-view"
window_rect = ((200, 120), (660, 458))  # with the title bar
show_status_bar = False
show_tab_view = False
show_toolbar = False
show_pathbar = False
show_sidebar = False
show_icon_preview = False
arrange_by = None
icon_size = 128
text_size = 13
label_pos = "bottom"
icon_locations = {"Liftoff.app": (165, 180), "Applications": (495, 180)}
