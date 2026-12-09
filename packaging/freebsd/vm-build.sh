#!/bin/sh
# Runs inside the FreeBSD VM of the release workflow, from the workspace: installs the build
# dependencies, then runs package.sh. Written for sh, since bash is not installed yet.
#
# pkg keeps the packages it downloads in .pkg-cache, which the workflow saves and restores
# between runs. pkg still reads the current catalog every time, and uses a cached file only
# when its checksum matches the catalog, so a new package version is always downloaded.
# Rust comes from rustup rather than the rust package, which is slow to download.
set -eu
export PKG_CACHEDIR="$PWD/.pkg-cache"
export ASSUME_ALWAYS_YES=yes
pkg install -y bash rustup-init pkgconf gtk3 libxkbcommon mesa-libs fontconfig
pkg clean -y # drop cached files that the catalog no longer lists, so the cache doesn't grow
rustup-init -y --profile minimal --default-toolchain stable
. "$HOME/.cargo/env"
bash packaging/freebsd/package.sh
