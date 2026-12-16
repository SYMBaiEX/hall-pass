"""dmgbuild settings. All layout coordinates are in Finder points."""
from pathlib import Path

stage = Path(defines["stage"])
app = stage / "Hall Pass.app"
files = [str(app)]
symlinks = {"Applications": "/Applications"}
icon = str(app / "Contents/Resources/HallPass.icns")
background = str(stage / "install.png")
window_rect = ((160, 160), (680, 532))
icon_locations = {"Hall Pass.app": (158, 239), "Applications": (522, 239)}
icon_size = 112
text_size = 14
format = "UDZO"
