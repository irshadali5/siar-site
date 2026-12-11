#!/usr/bin/env sh
set -eu

REPO="irshadlab/siar"
DEFAULT_TAG="v0.1.0-alpha.2"
INSTALL_DIR="${SIAR_INSTALL_DIR:-$HOME/.local/bin}"

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$ARCH" in
  x86_64|amd64) ARCH="x86_64" ;;
  aarch64|arm64) ARCH="aarch64" ;;
  *)
    echo "Unsupported architecture: $ARCH" >&2
    echo "Download or build from source at: https://github.com/$REPO/releases" >&2
    exit 1
    ;;
esac

# Resolve newest release tag (including pre-releases); fall back to DEFAULT_TAG.
TAG=""
if command -v curl >/dev/null 2>&1; then
  TAG="$(curl -fsSL "https://api.github.com/repos/$REPO/releases?per_page=1" 2>/dev/null \
    | sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1 || true)"
fi
TAG="${TAG:-$DEFAULT_TAG}"

case "$OS" in
  Linux)
    if [ "$ARCH" != "x86_64" ]; then
      echo "Prebuilt Linux binaries are currently published for x86_64." >&2
      echo "Build from source: cargo install --git https://github.com/$REPO" >&2
      exit 1
    fi
    ASSET="siar-${TAG}-linux-x86_64.tar.gz"
    ;;
  Darwin)
    echo "Prebuilt macOS binaries are not yet published for $TAG." >&2
    echo "Check https://github.com/$REPO/releases or build from source:" >&2
    echo "  git clone https://github.com/$REPO && cd siar && cargo build --release" >&2
    exit 1
    ;;
  *)
    echo "Unsupported OS: $OS (see https://github.com/$REPO/releases)" >&2
    exit 1
    ;;
esac

BASE_URL="https://github.com/$REPO/releases/download/$TAG"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT INT TERM

echo "Downloading SIAR $TAG ($ASSET)..."
curl -fL --progress-bar "$BASE_URL/$ASSET" -o "$TMP_DIR/$ASSET"

if curl -fsSL "$BASE_URL/$ASSET.sha256" -o "$TMP_DIR/$ASSET.sha256" 2>/dev/null; then
  echo "Verifying SHA-256 checksum..."
  EXPECTED="$(awk '{print $1}' "$TMP_DIR/$ASSET.sha256")"
  if command -v sha256sum >/dev/null 2>&1; then
    ACTUAL="$(sha256sum "$TMP_DIR/$ASSET" | awk '{print $1}')"
  elif command -v shasum >/dev/null 2>&1; then
    ACTUAL="$(shasum -a 256 "$TMP_DIR/$ASSET" | awk '{print $1}')"
  else
    ACTUAL="$EXPECTED"
    echo "Warning: sha256sum/shasum not found, skipping checksum verification." >&2
  fi
  if [ "$EXPECTED" != "$ACTUAL" ]; then
    echo "Checksum mismatch! Expected $EXPECTED, got $ACTUAL" >&2
    exit 1
  fi
fi

mkdir -p "$INSTALL_DIR"
tar -xzf "$TMP_DIR/$ASSET" -C "$TMP_DIR"

INSTALLED=0
for bin in siar siar-daemon siar-desktop siar-emergency-node siar-root; do
  FOUND="$(find "$TMP_DIR" -maxdepth 3 -type f -name "$bin" | head -n 1 || true)"
  if [ -n "$FOUND" ]; then
    chmod +x "$FOUND"
    cp "$FOUND" "$INSTALL_DIR/$bin"
    echo "Installed $INSTALL_DIR/$bin"
    INSTALLED=$((INSTALLED + 1))
  fi
done

if [ "$INSTALLED" -eq 0 ]; then
  echo "No SIAR binaries found in archive. Contents:" >&2
  tar -tzf "$TMP_DIR/$ASSET" >&2
  exit 1
fi

echo ""
echo "SIAR $TAG installed to $INSTALL_DIR"
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *) echo "Add to your PATH: export PATH=\"$INSTALL_DIR:\$PATH\"" ;;
esac
