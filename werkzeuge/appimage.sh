#!/bin/bash
# Baut builds/Tethered-x86_64.AppImage. Vorher muss bin/ aktuell sein (werkzeuge/bauen.sh).
#
# Läuft auf Debian oder Ubuntu und braucht Godot mit Exportvorlagen, Rust mit dem Ziel
# x86_64-unknown-linux-musl, patchelf und mksquashfs. Die Bibliotheken kommen aus dem System, auf dem es läuft.
set -e
cd "$(dirname "$0")/.."
bau=$(mktemp -d)
trap 'rm -r "$bau"' EXIT
app="$bau/AppDir"
mkdir -p "$app/usr/bin" "$app/usr/lib" builds

godot --headless --path . --export-release AppImage "$app/usr/bin/tethered"
patchelf --set-interpreter ld.so --set-rpath '$ORIGIN/../lib' "$app/usr/bin/tethered"

# Was Godot zur Laufzeit öffnet, mit allem, was daran hängt. libc bleibt draußen, die muss zum Lader passen,
# libwayland auch, die muss zum Grafiktreiber passen.
system=/usr/lib/x86_64-linux-gnu
namen="libX11.so.6 libXcursor.so.1 libXext.so.6 libXinerama.so.1 libXi.so.6 libXrandr.so.2 libXrender.so.1
    libxkbcommon.so.0 libGL.so.1 libGLX.so.0 libEGL.so.1 libasound.so.2 libpulse.so.0 libudev.so.1 libdbus-1.so.3
    libfontconfig.so.1 libgcc_s.so.1"
for name in $namen; do
    echo "$system/$name"
    ldd "$system/$name" | awk '$3 ~ /^\// { print $3 }'
done | sort -u | while read -r datei; do
    case ${datei##*/} in
        libc.so.* | libm.so.* | libdl.so.* | libpthread.so.* | librt.so.* | libresolv.so.*) continue ;;
    esac
    cp -Ln "$datei" "$app/usr/lib/"
done
chmod u+w "$app"/usr/lib/*
# Der Grafiktreiber liegt auf NixOS unter /run/opengl-driver.
patchelf --set-rpath '$ORIGIN:/run/opengl-driver/lib' "$app"/usr/lib/*.so*

cp werkzeuge/appimage/AppRun werkzeuge/appimage/tethered.desktop "$app/"
chmod +x "$app/AppRun"
cp LIZENZ.txt "$app/"
cp assets/grafik/icon.png "$app/tethered.png"
ln -s tethered.png "$app/.DirIcon"

ziel="${CARGO_TARGET_DIR:-rust/target}"
cargo build --release --target x86_64-unknown-linux-musl --target-dir "$ziel" \
    --manifest-path werkzeuge/appimage/starter/Cargo.toml
cp "$ziel/x86_64-unknown-linux-musl/release/starter" "$bau/starter"
# Daran erkennt man ein AppImage, Typ 2.
printf 'AI\x02' | dd of="$bau/starter" bs=1 seek=8 conv=notrunc status=none
mksquashfs "$app" "$bau/inhalt" -root-owned -noappend -comp gzip -b 1M -quiet -no-progress
cat "$bau/starter" "$bau/inhalt" > builds/Tethered-x86_64.AppImage
chmod +x builds/Tethered-x86_64.AppImage
ls -lh builds/Tethered-x86_64.AppImage
