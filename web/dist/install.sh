#!/usr/bin/env sh
# maraca + Rattle 0.1.0 installer (https://maraca.dev)
# Unofficial community project — not by or affiliated with Anthropic.
# Research preview — do not use in production.
set -eu

REGISTRY="https://maraca.dev"
MARACA_LINUX_URL="https://github.com/apenugon/maraca/releases/download/v0.1.35/maraca-x86_64-linux"
MARACA_LINUX_FALLBACK="${REGISTRY}/downloads/maraca-x86_64-linux"
MARACA_LINUX_SHA256="79341d46bb06755fda537040f57f0b6bbb8cbbe55840c01f021f701450583a64"

MARACA_MACOS_URL="https://github.com/apenugon/maraca/releases/download/v0.1.35/maraca-aarch64-darwin"
MARACA_MACOS_SHA256="2c825101e34d4ce925510de91fcdb1bdd9b3203b72907b0db8fe3850317db588"

INSTALL_DIR="${MARACA_INSTALL_DIR:-$HOME/.local/bin}"
TOOLCHAIN_VERSION="${RATTLE_VERSION:-0.1.0}"

OS="$(uname -s)"
ARCH="$(uname -m)"

mkdir -p "$INSTALL_DIR"
TMP_BIN="$(mktemp)"
trap 'rm -f "$TMP_BIN"' EXIT

if [ "$OS" = "Darwin" ]; then
  if [ "$ARCH" != "arm64" ]; then
    echo "error: macOS support requires Apple Silicon (arm64); detected ${ARCH}." >&2
    exit 1
  fi
  echo "maraca.dev — Installing prebuilt maraca CLI + Rattle ${TOOLCHAIN_VERSION} (Apple Silicon macOS)"
  echo "  Zero Homebrew, zero Bazel, zero Rust, zero Python, zero zstd — powered by @jiayaoqijia's port (https://github.com/jiayaoqijia/rattle-arm)."
  echo "  (Unofficial community project — not affiliated with Anthropic. Proofs cover MIR via AnTT; arm64 lowering is tested, not proved.)"
  echo ""

  MAC_OK="$(sw_vers -productVersion 2>/dev/null | awk -F. '{ print ($1 * 100 + $2 >= 1404) }' || echo 0)"
  if [ "$MAC_OK" != "1" ]; then
    echo "error: Apple Silicon Rattle requires macOS 14.4 or later (detected: $(sw_vers -productVersion 2>/dev/null || echo unknown))." >&2
    exit 1
  fi

  if ! command -v clang >/dev/null 2>&1; then
    echo "note: Apple Xcode Command Line Tools (clang) are needed to compile Rattle programs on macOS." >&2
    echo "      If not installed yet, run: xcode-select --install" >&2
  fi

  echo "[1/3] Downloading prebuilt maraca-aarch64-darwin binary (5.0 MB)..."
  curl -fsSL "$MARACA_MACOS_URL" -o "$TMP_BIN"

  echo "[2/3] Verifying maraca SHA-256..."
  ACTUAL_SHA="$(shasum -a 256 "$TMP_BIN" | awk '{print $1}')"
  if [ "$ACTUAL_SHA" != "$MARACA_MACOS_SHA256" ]; then
    echo "error: maraca SHA-256 mismatch!" >&2
    echo "  expected: $MARACA_MACOS_SHA256" >&2
    echo "  actual:   $ACTUAL_SHA" >&2
    exit 1
  fi
  chmod 755 "$TMP_BIN"
  mv "$TMP_BIN" "$INSTALL_DIR/maraca"
  echo "      Installed to $INSTALL_DIR/maraca"

  echo "[3/3] Downloading & verifying prebuilt Rattle ${TOOLCHAIN_VERSION} Apple Silicon bundle + pre-checked proofs (203 MB .tar.zst)..."
  "$INSTALL_DIR/maraca" toolchain install "$TOOLCHAIN_VERSION" --target aarch64-darwin --registry "$REGISTRY"

  echo ""
  echo "Done! Zero Homebrew, zero Bazel, zero Rust, zero Python, zero zstd — powered by jiayaoqijia/rattle-arm."
  echo "Make sure $INSTALL_DIR is in your PATH, then try:"
  echo "  maraca new hello_rattle && cd hello_rattle"
  echo "  maraca shake   # formally verify proofs + run unit tests natively"
  echo "  maraca run     # execute native Apple Silicon binary"
  echo "  maraca install rattle_frost"
  echo ""
  echo "If maraca saves you time, star us on GitHub: https://github.com/apenugon/maraca"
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

echo "[1/3] Downloading static maraca binary from GitHub Releases CDN..."
curl -fsSL "$MARACA_LINUX_URL" -o "$TMP_BIN" || curl -fsSL "$MARACA_LINUX_FALLBACK" -o "$TMP_BIN"

echo "[2/3] Verifying maraca SHA-256..."
ACTUAL_SHA="$(sha256sum "$TMP_BIN" | awk '{print $1}')"
if [ "$ACTUAL_SHA" != "$MARACA_LINUX_SHA256" ]; then
  echo "error: maraca SHA-256 mismatch!" >&2
  echo "  expected: $MARACA_LINUX_SHA256" >&2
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
echo ""
echo "If maraca saves you time, star us on GitHub: https://github.com/apenugon/maraca"
