#!/usr/bin/env bash
#
# Put the released Hearth package where the phone app expects it.
#
# The phone must carry exactly the package the desktop carries. A circle is the
# hash of the compiled rules, so a package built here — even from the same
# source — would be a different circle, and the phone would join nothing. So
# this never builds anything: it downloads the released file and refuses to go
# on unless its fingerprint is the one the desktop installer was made from.
#
# Produces:
#   phone/hearth/aboutme.happ   the rules, installed by src-tauri/src/lib.rs
#   phone/hearth/ui/            the screens, served by the phone app
#
# The screens are built from ui/ in this repository, not taken from the
# release, so that a fix to the screens reaches the phone before it is
# published (the call fix of 17 December 2026 is one). Screens are not part of
# a circle's identity: only the rules are, and they always come from the
# release. Set SCREENS_FROM_RELEASE=1 to use the released screens instead.
#
# Needs `hc` (Holochain's command-line tool), `curl`, `unzip` and `sha256sum`.

set -euo pipefail

VERSION="v0.4.1"
URL="https://github.com/topeuph-ai/hearth/releases/download/${VERSION}/hearth.webhapp"
# The same file is in the desktop installer (hearth-desktop/pouch) and in
# workdir/ of this repository at the release; all three were checked equal.
SHA256="59fecfeab2ffef152ad2f4e0472484ee8b6a1c64f018c633e7a25a5df5b82b48"

here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="$here/hearth"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

echo "Fetching Hearth ${VERSION}..."
curl -fsSL -o "$work/hearth.webhapp" "$URL"

actual="$(sha256sum "$work/hearth.webhapp" | cut -d' ' -f1)"
if [ "$actual" != "$SHA256" ]; then
  echo "The downloaded package is not the one the desktop runs." >&2
  echo "  expected $SHA256" >&2
  echo "  got      $actual" >&2
  exit 1
fi

hc web-app unpack -o "$work/unpacked" "$work/hearth.webhapp"

happ="$(find "$work/unpacked" -name '*.happ' | head -n1)"
ui_zip="$(find "$work/unpacked" -name '*.zip' | head -n1)"
if [ -z "$happ" ] || [ -z "$ui_zip" ]; then
  echo "The package did not contain both the rules (.happ) and the screens (.zip)." >&2
  ls -R "$work/unpacked" >&2
  exit 1
fi

rm -rf "$out"
mkdir -p "$out/ui"
cp "$happ" "$out/aboutme.happ"

# A newer coordinator than the release, if one has been put here. Packed on
# the same machine as the desktop installer, never on this runner: the rules'
# wasm differs by build machine (see FROZEN.sha256), and a phone with rules
# built here would be in a different network from every desktop. Coordinators
# do not change which network a circle is; the rules do, and they are the same.
if [ -f "$here/hearth-rules/aboutme.happ" ]; then
  echo "Using the rules package in phone/hearth-rules/ (newer coordinator, same rules)."
  cp "$here/hearth-rules/aboutme.happ" "$out/aboutme.happ"
fi

# The screens were zipped on Windows, with backslashes in their paths. unzip
# turns them into folders and says so; exit code 1 means "warning", not failure.
unzip -q "$ui_zip" -d "$out/ui" || [ $? -eq 1 ]

if [ "${SCREENS_FROM_RELEASE:-0}" != "1" ]; then
  echo "Building the screens from ui/..."
  repo="$(cd "$here/.." && pwd)"
  (cd "$repo/ui" && npm ci --no-audit --no-fund && npm run build)
  rm -rf "$out/ui"
  cp -r "$repo/ui/dist" "$out/ui"
fi

if [ ! -f "$out/ui/index.html" ] || ! ls "$out/ui/assets/"*.js >/dev/null 2>&1; then
  echo "The screens did not unpack into index.html and assets/." >&2
  ls -R "$out/ui" >&2
  exit 1
fi

echo "Hearth ${VERSION} is in place:"
ls -l "$out/aboutme.happ"
ls "$out/ui" "$out/ui/assets"
