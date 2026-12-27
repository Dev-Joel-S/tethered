#!/bin/bash
# Baut den Rust-Code für Linux und Windows und legt beide Bibliotheken nach bin/.
#
# werkzeuge/bauen.sh          fertige Fassung für beide Systeme
# werkzeuge/bauen.sh schnell  nur Linux, für zwischendurch (baut schneller, läuft langsamer)
set -e
cd "$(dirname "$0")/../rust"
ziel="${CARGO_TARGET_DIR:-target}"

if [ "$1" = schnell ]; then
    cargo build
    cp "$ziel/debug/libtethered.so" ../bin/
    exit
fi

cargo build --release --target x86_64-unknown-linux-gnu --target x86_64-pc-windows-gnu
cp "$ziel/x86_64-unknown-linux-gnu/release/libtethered.so" ../bin/
cp "$ziel/x86_64-pc-windows-gnu/release/tethered.dll" ../bin/
ls -lh ../bin
