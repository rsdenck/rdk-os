#!/usr/bin/env bash
# Aurora Desktop | 1.0 | Protótipo RDK OS | rsdenck/rdk-os
set -euo pipefail
cd "$(dirname "$0")"
if [[ ${1:-} == --qml ]]; then
 for exe in /usr/lib/qt6/bin/qml qml6 qml-qt6; do
   if command -v "$exe" >/dev/null; then exec "$exe" "$PWD/qml/Main.qml"; fi
 done
 echo "Instale qml-qt6" >&2
 exit 1
fi
rustc --edition=2021 --test core.rs -o test-core
./test-core
rustc --edition=2021 -O --crate-type staticlib core.rs -o libaurora.a
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release >/dev/null
cmake --build build -j"$(nproc)"
exec ./aurora
