#!/bin/bash
# Baut builds/Tethered-windows.zip mit tethered.exe und tethered.dll. Vorher muss bin/ aktuell sein (werkzeuge/bauen.sh).
# Braucht Godot mit Exportvorlagen und zip.
set -e
cd "$(dirname "$0")/.."
mkdir -p builds/windows
rm -f builds/windows/tethered.* builds/Tethered-windows.zip
godot --headless --path . --export-release Windows builds/windows/tethered.exe
cp LICENSE builds/windows/LICENSE.txt
cd builds/windows
zip -9 -q ../Tethered-windows.zip tethered.exe tethered.dll LICENSE.txt
cd ..
ls -la Tethered-windows.zip
