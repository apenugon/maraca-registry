#!/usr/bin/env sh
# maraca + Bazel + Rattle 0.1.0 installer (https://maraca.dev)
# Research preview — do not use in production.
set -eu

REGISTRY="https://maraca.dev"
MARACA_BIN_URL="https://github.com/apenugon/maraca/releases/download/v0.1.0/maraca-x86_64-linux"
MARACA_FALLBACK_URL="${REGISTRY}/downloads/maraca-x86_64-linux"
MARACA_SHA256="1d3b44bedf2676ced77a7cb48f76e404d70c83fb882748b8dac2d2789eb8aa14"
RATTLE_ARM_REPO="https://github.com/jiayaoqijia/rattle-arm.git"
BAZELISK_URL="https://github.com/bazelbuild/bazelisk/releases/download/v1.26.0/bazelisk-linux-amd64"
BAZELISK_SHA256="6539c12842ad76966f3d493e8f80d67caa84ec4a000e220d5459833c967c12bc"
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
  echo "  (Research preview: proofs cover MIR via AnTT; arm64 lowering via mirc + clang is tested, not proved.)"
  echo ""

  MAC_OK="$(sw_vers -productVersion 2>/dev/null | awk -F. '{ print ($1 * 100 + $2 >= 1404) }' || echo 0)"
  if [ "$MAC_OK" != "1" ]; then
    echo "error: jiayaoqijia/rattle-arm requires macOS 14.4 or later (detected: $(sw_vers -productVersion 2>/dev/null || echo unknown))." >&2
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

IS_NIXOS=0
NIXOS_HAS_NIX_LD=0
if [ -f /etc/NIXOS ]; then
  IS_NIXOS=1
  LD_TARGET="$(readlink -f /lib64/ld-linux-x86-64.so.2 2>/dev/null || true)"
  case "$LD_TARGET" in
    *nix-ld*) NIXOS_HAS_NIX_LD=1 ;;
  esac
fi

nix_install_pkg() {
  pkg="$1"
  out_link="$2"
  mkdir -p "$HOME/.maraca"
  if command -v nix >/dev/null 2>&1; then
    if nix --extra-experimental-features "nix-command flakes" build "nixpkgs#${pkg}.out" --out-link "$out_link"; then
      return 0
    fi
    if nix --extra-experimental-features "nix-command flakes" build "github:NixOS/nixpkgs/nixpkgs-unstable#${pkg}.out" --out-link "$out_link"; then
      return 0
    fi
  fi
  if command -v nix-build >/dev/null 2>&1; then
    if nix-build '<nixpkgs>' -A "$pkg" -o "$out_link"; then
      return 0
    fi
  fi
  return 1
}

is_bazelisk_file() {
  f="$1"
  [ -f "$f" ] || return 1
  real_f="$(readlink -f "$f" 2>/dev/null || echo "$f")"
  case "$real_f" in
    *bazelisk*) return 0 ;;
    /nix/store/*) return 1 ;;
  esac
  f_sha="$(sha256sum "$f" 2>/dev/null | awk '{print $1}' || true)"
  if [ "$f_sha" = "$BAZELISK_SHA256" ]; then
    return 0
  fi
  if grep -qa "releases.bazel.build" "$f" 2>/dev/null; then
    return 0
  fi
  return 1
}

echo "maraca.dev — Installing maraca CLI + Bazel + prebuilt Stage-5 Rattle ${TOOLCHAIN_VERSION}"
echo "  (Research preview: not security audited; do not use in production.)"
echo ""

mkdir -p "$INSTALL_DIR"
TMP_BIN="$(mktemp)"
TMP_BAZ="$(mktemp)"
trap 'rm -f "$TMP_BIN" "$TMP_BAZ"' EXIT

echo "[1/4] Downloading static maraca binary from GitHub Releases CDN..."
curl -fsSL "$MARACA_BIN_URL" -o "$TMP_BIN" || curl -fsSL "$MARACA_FALLBACK_URL" -o "$TMP_BIN"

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

echo "[3/4] Checking Bazel..."
if [ "$IS_NIXOS" -eq 1 ]; then
  # On NixOS without programs.nix-ld, /lib64/ld-linux-x86-64.so.2 is stub-ld,
  # so generic Bazelisk-downloaded Bazel binaries cannot run. Remove any
  # previously installed Bazelisk in $INSTALL_DIR/bazel and use native nixpkgs#bazel_9.
  if [ "$NIXOS_HAS_NIX_LD" -eq 0 ] && [ -e "$INSTALL_DIR/bazel" ] && is_bazelisk_file "$INSTALL_DIR/bazel"; then
    echo "      NixOS detected without nix-ld: removing previously installed Bazelisk at $INSTALL_DIR/bazel"
    echo "      (generic Bazelisk binaries cannot run under NixOS stub-ld)."
    rm -f "$INSTALL_DIR/bazel"
  fi

  EXISTING_BAZEL=""
  for cand in "$(command -v bazel 2>/dev/null || true)" "$INSTALL_DIR/bazel"; do
    [ -n "$cand" ] && [ -x "$cand" ] || continue
    if [ "$NIXOS_HAS_NIX_LD" -eq 0 ] && is_bazelisk_file "$cand"; then
      continue
    fi
    BAZ_VER="$(USE_BAZEL_VERSION=latest "$cand" --version 2>/dev/null | head -n 1 || true)"
    case "$BAZ_VER" in
      "bazel 9."*) EXISTING_BAZEL="$cand"; break ;;
    esac
  done

  if [ -n "$EXISTING_BAZEL" ]; then
    echo "      Found existing NixOS Bazel 9 ($EXISTING_BAZEL) — skipping Bazel install."
  else
    echo "      NixOS detected (Rattle uses Bazel 9 to build & check proofs)."
    if [ "$NIXOS_HAS_NIX_LD" -eq 0 ]; then
      echo "      programs.nix-ld is not enabled, so generic Bazelisk binaries fail under stub-ld."
    fi
    echo "      Installing native NixOS Bazel 9 (nixpkgs#bazel_9) to $HOME/.maraca/nix-bazel..."
    NIX_BAZEL_LINK="$HOME/.maraca/nix-bazel"
    if nix_install_pkg bazel_9 "$NIX_BAZEL_LINK"; then
      NIX_BAZEL_BIN="$(find "$NIX_BAZEL_LINK/bin" -maxdepth 1 -type f -name 'bazel-[0-9]*' ! -name 'bazel-execlog' | sort | tail -n 1 || true)"
      if [ -z "$NIX_BAZEL_BIN" ]; then
        NIX_BAZEL_BIN="$NIX_BAZEL_LINK/bin/bazel"
      fi
      ln -sf "$NIX_BAZEL_BIN" "$INSTALL_DIR/bazel"
      echo "      Installed native NixOS Bazel 9 -> $INSTALL_DIR/bazel"
    else
      echo "warning: could not install nixpkgs#bazel_9 automatically." >&2
      echo "  Run inside: nix-shell -p bazel_9 gcc" >&2
    fi
  fi

  if ! command -v cc >/dev/null 2>&1 && ! command -v gcc >/dev/null 2>&1; then
    if [ ! -x "$HOME/.maraca/nix-gcc/bin/gcc" ]; then
      echo "      NixOS detected without gcc in PATH (Bazel needs gcc for linking)."
      echo "      Installing native NixOS gcc (nixpkgs#gcc) to $HOME/.maraca/nix-gcc..."
      if nix_install_pkg gcc "$HOME/.maraca/nix-gcc"; then
        echo "      Installed native NixOS gcc to $HOME/.maraca/nix-gcc (maraca uses it automatically)."
      else
        echo "warning: could not install nixpkgs#gcc automatically. Run inside: nix-shell -p bazel_9 gcc" >&2
      fi
    fi
  fi

  if ! command -v zstd >/dev/null 2>&1; then
    if [ ! -x "$HOME/.maraca/nix-zstd/bin/zstd" ]; then
      echo "      NixOS detected without zstd (needed to unpack the Rattle toolchain)."
      echo "      Installing native NixOS zstd (nixpkgs#zstd) to $HOME/.maraca/nix-zstd..."
      nix_install_pkg zstd "$HOME/.maraca/nix-zstd" || true
    fi
    if [ -x "$HOME/.maraca/nix-zstd/bin/zstd" ]; then
      ln -sf "$HOME/.maraca/nix-zstd/bin/zstd" "$INSTALL_DIR/zstd"
      PATH="$HOME/.maraca/nix-zstd/bin:$PATH"
      export PATH
    fi
  fi
else
  if command -v bazel >/dev/null 2>&1 || command -v bazelisk >/dev/null 2>&1 || [ -x "$INSTALL_DIR/bazel" ]; then
    echo "      Found existing bazel/bazelisk — skipping Bazel install."
  else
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
  fi
fi

echo "[4/4] Installing prebuilt Stage-5 Rattle ${TOOLCHAIN_VERSION} + AnTT toolchain..."
if ! command -v zstd >/dev/null 2>&1; then
  echo "error: \`zstd\` is required to unpack the .tar.zst toolchain." >&2
  echo "  On Ubuntu/Debian: sudo apt-get update && sudo apt-get install -y zstd gcc" >&2
  echo "  On Fedora:        sudo dnf install -y zstd gcc" >&2
  echo "  On Arch:          sudo pacman -S zstd gcc" >&2
  echo "  On NixOS:         nix-shell -p zstd gcc" >&2
  exit 1
fi
"$INSTALL_DIR/maraca" toolchain install "$TOOLCHAIN_VERSION" --registry "$REGISTRY"

if [ "$IS_NIXOS" -eq 0 ] && ! command -v cc >/dev/null 2>&1 && ! command -v gcc >/dev/null 2>&1; then
  echo ""
  echo "note: no C compiler (gcc/cc) detected in PATH; Bazel needs gcc when linking (e.g. sudo apt install gcc)."
fi

echo ""
echo "Done! Make sure $INSTALL_DIR is in your PATH, then try:"
echo "  maraca new hello_rattle && cd hello_rattle"
echo "  maraca shake   # verify contract + run tests"
echo "  maraca run     # execute verified binary"
