#!/usr/bin/env sh
# maraca + Bazelisk + Rattle 0.1.0 installer (https://maraca.dev)
# Research preview — do not use in production.
set -eu

REGISTRY="https://maraca.dev"
MARACA_BIN_URL="${REGISTRY}/downloads/maraca-x86_64-linux"
MARACA_SHA256="0aae7b246c4079a1494d379cd817e6b44c324c792feb1e327fab97dd6d8bf0e8"
BAZELISK_URL="https://github.com/bazelbuild/bazelisk/releases/download/v1.26.0/bazelisk-linux-amd64"
BAZELISK_SHA256="6539c12842ad76966f3d493e8f80d67caa84ec4a000e220d5459833c967c12bc"
INSTALL_DIR="${MARACA_INSTALL_DIR:-$HOME/.local/bin}"
TOOLCHAIN_VERSION="${RATTLE_VERSION:-0.1.0}"

OS="$(uname -s)"
ARCH="$(uname -m)"
if [ "$OS" = "Darwin" ]; then
  echo "macOS (${ARCH}) support is coming soon! Rattle currently targets x86-64 Linux." >&2
  exit 1
fi
if [ "$OS" != "Linux" ] || [ "$ARCH" != "x86_64" ]; then
  echo "error: Rattle currently only supports x86-64 Linux (detected: ${OS} ${ARCH}). macOS support coming soon." >&2
  exit 1
fi

echo "maraca.dev — Installing maraca CLI + Bazel + prebuilt Stage-5 Rattle ${TOOLCHAIN_VERSION}"
echo "  (Research preview: not security audited; do not use in production.)"
echo ""

mkdir -p "$INSTALL_DIR"
TMP_BIN="$(mktemp)"
TMP_BAZ="$(mktemp)"
trap 'rm -f "$TMP_BIN" "$TMP_BAZ"' EXIT

echo "[1/4] Downloading static maraca binary from ${MARACA_BIN_URL}..."
curl -fsSL "$MARACA_BIN_URL" -o "$TMP_BIN"

echo "[2/4] Verifying maraca SHA-256..."
ACTUAL_SHA="$(sha256sum "$TMP_BIN" | awk '{print $1}')"
if [ "$ACTUAL_SHA" != "$MARACA_SHA256" ]; then
  echo "error: maraca SHA-256 mismatch!" >&2
  echo "  expected: $MARACA_SHA256" >&2
  echo "  actual:   $ACTUAL_SHA" >&2
  exit 1
fi
chmod 755 "$TMP_BIN"
mv "$TMP_BIN" "$INSTALL_DIR/maraca"
echo "      Installed to $INSTALL_DIR/maraca"

echo "[3/4] Checking Bazel / Bazelisk..."
if command -v bazel >/dev/null 2>&1 || command -v bazelisk >/dev/null 2>&1 || [ -x "$INSTALL_DIR/bazel" ]; then
  echo "      Found existing bazel/bazelisk — skipping Bazel install."
else
  if [ -e /lib64/ld-linux-x86-64.so.2 ]; then
    echo "      Bazel was not found (Rattle uses Bazel to build & check proofs)."
    echo "      Installing Bazelisk v1.26.0 to $INSTALL_DIR/bazel..."
    curl -fsSL "$BAZELISK_URL" -o "$TMP_BAZ"
    BAZ_SHA="$(sha256sum "$TMP_BAZ" | awk '{print $1}')"
    if [ "$BAZ_SHA" != "$BAZELISK_SHA256" ]; then
      echo "error: Bazelisk SHA-256 mismatch (expected $BAZELISK_SHA256, got $BAZ_SHA)" >&2
      exit 1
    fi
    chmod 755 "$TMP_BAZ"
    mv "$TMP_BAZ" "$INSTALL_DIR/bazel"
    echo "      Installed Bazelisk to $INSTALL_DIR/bazel (first build will auto-fetch Bazel 9.3.1)."
  elif [ -f /etc/NIXOS ] && command -v nix >/dev/null 2>&1; then
    echo "      Bazel was not found (Rattle uses Bazel to build & check proofs)."
    echo "      NixOS detected without nix-ld — installing native bazel via nix profile..."
    if nix profile install nixpkgs#bazel; then
      echo "      Installed native NixOS bazel."
    else
      echo "warning: could not auto-install bazel via nix. Run: nix-shell -p bazel gcc" >&2
    fi
  else
    echo "warning: bazel not found. Install Bazelisk from https://bazel.build/install/bazelisk" >&2
  fi
fi

echo "[4/4] Installing prebuilt Stage-5 Rattle ${TOOLCHAIN_VERSION} + AnTT toolchain..."
if ! command -v zstd >/dev/null 2>&1; then
  echo "error: \`zstd\` is required to unpack the .tar.zst toolchain." >&2
  echo "  On Ubuntu/Debian: sudo apt-get update && sudo apt-get install -y zstd gcc" >&2
  echo "  On Fedora:        sudo dnf install -y zstd gcc" >&2
  echo "  On Arch:          sudo pacman -S zstd gcc" >&2
  exit 1
fi
"$INSTALL_DIR/maraca" toolchain install "$TOOLCHAIN_VERSION" --registry "$REGISTRY"

if ! command -v cc >/dev/null 2>&1 && ! command -v gcc >/dev/null 2>&1; then
  echo ""
  echo "note: no C compiler (gcc/cc) detected in PATH; Bazel needs gcc when linking (e.g. sudo apt install gcc)."
fi

echo ""
echo "Done! Make sure $INSTALL_DIR is in your PATH, then try:"
echo "  maraca new hello_rattle && cd hello_rattle"
echo "  maraca shake   # verify contract + run tests"
echo "  maraca run     # execute verified binary"
