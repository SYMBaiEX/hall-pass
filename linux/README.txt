Hall Pass for Linux x86_64

Extract the complete archive and run ./hall-pass from the Hall-Pass folder.
Keep bin and Resources beside the launcher when moving or updating it.
No administrator privileges are required.

The build targets Ubuntu 24.04 x86_64 with glibc, a Wayland or X11 desktop
and a graphics driver with Vulkan support. If startup reports a missing
library, run ldd bin/hall-pass and install the missing system package.

Open Explore and choose a path to install. The bundled course snapshot lets
you install and study without an internet connection. Reconnect to check for
newer paths.

Python lessons use the bundled Wasmtime and CPython runtime. Your library
and practice live in the Hall Pass folder under XDG_DATA_HOME, normally
~/.local/share/Hall Pass. To update, close the app and extract the latest
archive. Keep your saved work folder.

Optional application menu entry

From the extracted folder, run the following commands after choosing a
permanent location. Your desktop session needs ~/.local/bin on PATH.

    data="${XDG_DATA_HOME:-$HOME/.local/share}"
    mkdir -p "$HOME/.local/bin"
    ln -s "$PWD/hall-pass" "$HOME/.local/bin/hall-pass"
    install -Dm644 Resources/Art/AppIcon.svg "$data/icons/hicolor/scalable/apps/org.hallpass.HallPass.svg"
    install -Dm644 org.hallpass.HallPass.desktop "$data/applications/org.hallpass.HallPass.desktop"

The launcher symlink points at this folder. Update it if you move the app.

License and dependency notices are in Resources, including the marketplace
and python subfolders. THIRD_PARTY.md covers all platforms. This build
omits components specific to Apple devices.
