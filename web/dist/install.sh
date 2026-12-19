#!/usr/bin/env sh
# maraca + Rattle 0.1.0 installer (https://maraca.dev)
# Unofficial community project — not by or affiliated with Anthropic.
# Research preview — do not use in production.
set -eu

REGISTRY="https://maraca.dev"
MARACA_BIN_URL="https://github.com/apenugon/maraca/releases/download/v0.1.0/maraca-x86_64-linux"
MARACA_FALLBACK_URL="${REGISTRY}/downloads/maraca-x86_64-linux"
MARACA_SHA256="bb5e8346a38930556ccbc475884ae8e268801234b55e65dbbe640b1ed5bb1ddf"
RATTLE_ARM_REPO="https://github.com/jiayaoqijia/rattle-arm.git"
INSTALL_DIR="${MARACA_INSTALL_DIR:-$HOME/.local/bin}"
TOOLCHAIN_VERSION="${RATTLE_VERSION:-0.1.0}"

OS="$(uname -s)"
ARCH="$(uname -m)"

if [ "$OS" = "Darwin" ]; then
  if [ "$ARCH" != "arm64" ]; then
    echo "error: macOS support requires Apple Silicon (arm64); detected ${ARCH}." >&2
    exit 1
  fi
  echo "maraca.dev — Installing maraca CLI + Rattle ${TOOLCHAIN_VERSION} for Apple Silicon macOS (aarch64-darwin)"
  echo "  Community Apple Silicon port by @jiayaoqijia: https://github.com/jiayaoqijia/rattle-arm"
  echo "  (Unofficial research preview — not affiliated with Anthropic; proofs cover MIR via AnTT, arm64 lowering is tested not proved.)"
  echo ""

  MAC_OK="$(sw_vers -productVersion 2>/dev/null | awk -F. '{ print ($1 * 100 + $2 >= 1404) }' || echo 0)"
  if [ "$MAC_OK" != "1" ]; then
    echo "error: Apple Silicon Rattle requires macOS 14.4 or later (detected: $(sw_vers -productVersion 2>/dev/null || echo unknown))." >&2
    exit 1
  fi

  if ! command -v clang >/dev/null 2>&1; then
    echo "error: Apple Xcode Command Line Tools (clang) are required. Run:" >&2
    echo "  xcode-select --install" >&2
    exit 1
  fi

  if ! command -v brew >/dev/null 2>&1; then
    echo "error: Homebrew is required for GNU tools (bash, coreutils, findutils, gawk, gnu-sed)." >&2
    echo "  Install Homebrew from https://brew.sh and re-run this script." >&2
    exit 1
  fi

  if ! command -v rustup >/dev/null 2>&1 && ! command -v cargo >/dev/null 2>&1; then
    echo "error: rustup / cargo is required to build maraca + antt + mirc on macOS. Run:" >&2
    echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh" >&2
    exit 1
  fi
  if [ -d "${CARGO_HOME:-$HOME/.cargo}/bin" ]; then
    PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
    export PATH
  fi

  echo "[1/3] Checking Homebrew GNU tools required by rattle-arm..."
  MISSING_BREW=""
  for pkg in bash coreutils findutils gawk gnu-sed; do
    if ! brew list --formula "$pkg" >/dev/null 2>&1; then
      MISSING_BREW="${MISSING_BREW} ${pkg}"
    fi
  done
  if [ -n "$MISSING_BREW" ]; then
    echo "      Installing missing Homebrew packages:${MISSING_BREW}..."
    # shellcheck disable=SC2086
    brew install $MISSING_BREW
  else
    echo "      All required GNU tools present."
  fi

  echo "[2/3] Installing maraca CLI to $INSTALL_DIR/maraca..."
  mkdir -p "$INSTALL_DIR" "$HOME/.maraca/cli"
  cargo install --locked --force --git https://github.com/apenugon/maraca --root "$HOME/.maraca/cli"
  ln -sf "$HOME/.maraca/cli/bin/maraca" "$INSTALL_DIR/maraca"
  echo "      Installed to $INSTALL_DIR/maraca"

  echo "[3/3] Installing Apple Silicon Rattle ${TOOLCHAIN_VERSION} (jiayaoqijia/rattle-arm)..."
  TC_NAME="rattle-${TOOLCHAIN_VERSION}-aarch64-darwin"
  TC_DIR="$HOME/.maraca/toolchains/${TC_NAME}"
  mkdir -p "$HOME/.maraca/toolchains"
  if [ ! -d "$TC_DIR/.git" ]; then
    git clone --depth 1 "$RATTLE_ARM_REPO" "$TC_DIR"
  else
    echo "      Found existing rattle-arm checkout at $TC_DIR"
  fi
  BREW_BASH="$(brew --prefix bash)/bin/bash"
  [ -x "$BREW_BASH" ] || BREW_BASH="bash"
  if [ ! -x "$TC_DIR/rattle/build/native/rattle" ]; then
    echo "      Building rattle-arm natively (first build takes several hours and is resumable if interrupted)..."
    (cd "$TC_DIR" && "$BREW_BASH" rattle/macos/build.sh)
  else
    echo "      Found existing native compiler at $TC_DIR/rattle/build/native/rattle"
  fi
  mkdir -p "$HOME/.maraca"
  if [ ! -f "$HOME/.maraca/config.toml" ]; then
    printf 'registry = "%s"\nactive_toolchain = "%s"\n' "$REGISTRY" "$TC_NAME" > "$HOME/.maraca/config.toml"
  elif grep -q '^active_toolchain' "$HOME/.maraca/config.toml"; then
    sed -i.bak "s|^active_toolchain = .*|active_toolchain = \"${TC_NAME}\"|" "$HOME/.maraca/config.toml" && rm -f "$HOME/.maraca/config.toml.bak"
  else
    printf 'active_toolchain = "%s"\n' "$TC_NAME" >> "$HOME/.maraca/config.toml"
  fi

  echo ""
  echo "Done! Powered by jiayaoqijia/rattle-arm (https://github.com/jiayaoqijia/rattle-arm)."
  echo "Make sure $INSTALL_DIR is in your PATH, then try:"
  echo "  maraca new hello_rattle && cd hello_rattle"
  echo "  maraca build   # compile natively for arm64 macOS"
  echo "  maraca install andrewframes"
  exit 0
fi

if [ "$OS" != "Linux" ] || [ "$ARCH" != "x86_64" ]; then
  echo "error: unsupported platform (${OS} ${ARCH}). Supported: x86-64 Linux and Apple Silicon macOS (arm64)." >&2
  exit 1
fi

echo "maraca.dev — Installing static maraca CLI + Stage-5 Rattle ${TOOLCHAIN_VERSION} (x86-64 Linux)"
echo "  Zero external dependencies: no Bazel, no gcc, no zstd, no Rust required."
echo "  (Unofficial community project — not affiliated with Anthropic. Research preview; do not use in production.)"
echo ""

mkdir -p "$INSTALL_DIR"
TMP_BIN="$(mktemp)"
trap 'rm -f "$TMP_BIN"' EXIT

echo "[1/3] Downloading static maraca binary from GitHub Releases CDN..."
curl -fsSL "$MARACA_BIN_URL" -o "$TMP_BIN" || curl -fsSL "$MARACA_FALLBACK_URL" -o "$TMP_BIN"

echo "[2/3] Verifying maraca SHA-256..."
ACTUAL_SHA="$(sha256sum "$TMP_BIN" | awk '{print $1}')"
if [ "$ACTUAL_SHA" != "$MARACA_SHA256" ]; then
  echo "error: maraca SHA-256 mismatch!" >&2
  echo "  expected: $MARACA_SHA256" >&2
  echo "  actual:   $ACTUAL_SHA" >&2
  exit 1
fi
chmod 755 "$TMP_BIN"
mv "$TMP_BIN" "$INSTALL_DIR/maraca"
echo "      Installed static binary to $INSTALL_DIR/maraca"

echo "[3/3] Installing prebuilt Stage-5 Rattle ${TOOLCHAIN_VERSION} + AnTT toolchain (in-process zstd unpack)..."
"$INSTALL_DIR/maraca" toolchain install "$TOOLCHAIN_VERSION" --registry "$REGISTRY"

echo ""
echo "Done! Zero external dependencies needed — make sure $INSTALL_DIR is in your PATH, then try:"
echo "  maraca new hello_rattle && cd hello_rattle"
echo "  maraca shake   # prove contract + run tests (~2s, zero Bazel/gcc)"
echo "  maraca run     # execute verified static ELF binary"
echo "  maraca install andrewframes"
