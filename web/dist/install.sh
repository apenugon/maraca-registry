#!/usr/bin/env sh
# maraca + Rattle 0.1.0 installer (https://maraca.dev)
# Research preview — do not use in production.
set -eu

REGISTRY="https://maraca.dev"
MARACA_BIN_URL="${REGISTRY}/downloads/maraca-x86_64-linux"
MARACA_SHA256="ad34f67301f01eb36a7517d6193666c76f86d147ac08942415b15f53c8d5f55f"
INSTALL_DIR="${MARACA_INSTALL_DIR:-$HOME/.local/bin}"
TOOLCHAIN_VERSION="${RATTLE_VERSION:-0.1.0}"

OS="$(uname -s)"
ARCH="$(uname -m)"
if [ "$OS" != "Linux" ] || [ "$ARCH" != "x86_64" ]; then
  echo "error: Rattle currently only supports x86-64 Linux (detected: ${OS} ${ARCH})." >&2
  exit 1
fi

echo "maraca.dev — Installing maraca CLI + prebuilt Stage-5 Rattle ${TOOLCHAIN_VERSION}"
echo "  (Research preview: not security audited; do not use in production.)"
echo ""

mkdir -p "$INSTALL_DIR"
TMP_BIN="$(mktemp)"
trap 'rm -f "$TMP_BIN"' EXIT

echo "[1/3] Downloading static maraca binary from ${MARACA_BIN_URL}..."
curl -fsSL "$MARACA_BIN_URL" -o "$TMP_BIN"

echo "[2/3] Verifying SHA-256..."
ACTUAL_SHA="$(sha256sum "$TMP_BIN" | awk '{print $1}')"
if [ "$ACTUAL_SHA" != "$MARACA_SHA256" ]; then
  echo "error: SHA-256 mismatch!" >&2
  echo "  expected: $MARACA_SHA256" >&2
  echo "  actual:   $ACTUAL_SHA" >&2
  exit 1
fi
echo "      SHA-256 ok: $ACTUAL_SHA"

chmod 755 "$TMP_BIN"
mv "$TMP_BIN" "$INSTALL_DIR/maraca"
echo "      Installed to $INSTALL_DIR/maraca"

echo "[3/3] Installing prebuilt Stage-5 Rattle ${TOOLCHAIN_VERSION} + AnTT toolchain..."
"$INSTALL_DIR/maraca" toolchain install "$TOOLCHAIN_VERSION" --registry "$REGISTRY"

echo ""
echo "Done! Make sure $INSTALL_DIR is in your PATH, then try:"
echo "  maraca new my_seed --lib && cd my_seed"
echo "  maraca add fin_money"
echo "  maraca shake"
