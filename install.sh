#!/bin/sh
# Install or update tocapu on macOS:
#   curl -fsSL https://raw.githubusercontent.com/limeflash/tocapu/main/install.sh | sh
# Downloads the latest release, checks it against SHA256SUMS and puts tocapu in ~/.local/bin.
# Running it again is the update (docs/DESIGN.md 7.3).
#   TOCAPU_VERSION      a release to install, for example v0.1.0; default the latest
#   TOCAPU_BIN_DIR      where tocapu goes; default ~/.local/bin
#   TOCAPU_RELEASE_URL  another place to take the archives from: a URL or a local folder
# The macOS build is compiled and signed by the release workflow; it has not been used on a Mac yet.
set -eu

repo=limeflash/tocapu
if [ -n "${TOCAPU_RELEASE_URL:-}" ]; then base=$TOCAPU_RELEASE_URL
elif [ -n "${TOCAPU_VERSION:-}" ]; then base=https://github.com/$repo/releases/download/$TOCAPU_VERSION
else base=https://github.com/$repo/releases/latest/download
fi
bin_dir=${TOCAPU_BIN_DIR:-$HOME/.local/bin}
if [ "$(uname -s)" != Darwin ]; then echo "No release for $(uname -s)." >&2; exit 1; fi
asset=tocapu-macos-universal.tar.gz

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
for name in "$asset" SHA256SUMS; do
    if [ -d "$base" ]; then cp "$base/$name" "$tmp/$name"; else curl -fsSL "$base/$name" -o "$tmp/$name"; fi
done
expected=$(awk -v a="$asset" '$2 == a || $2 == "*" a { print $1 }' "$tmp/SHA256SUMS")
actual=$(shasum -a 256 "$tmp/$asset" | awk '{ print $1 }')
if [ -z "$expected" ] || [ "$expected" != "$actual" ]; then
    echo "The download does not match SHA256SUMS; nothing was installed." >&2
    exit 1
fi
echo "SHA-256 matches: $actual"

tar -xzf "$tmp/$asset" -C "$tmp"
mkdir -p "$bin_dir"
updated=no
[ -e "$bin_dir/tocapu" ] && updated=yes
# Complete in the same folder first, then renamed over the old name: running copies keep the old file's
# contents, and a signed binary is never overwritten in place.
cp "$tmp/tocapu/tocapu" "$bin_dir/tocapu.new-$$"
chmod 755 "$bin_dir/tocapu.new-$$"
mv -f "$bin_dir/tocapu.new-$$" "$bin_dir/tocapu"
if [ "$updated" = yes ]; then "$bin_dir/tocapu" stop --retire >/dev/null 2>&1 || true; fi
echo "Installed $bin_dir/tocapu"

case ":$PATH:" in
    *":$bin_dir:"*) ;;
    *) echo "Add $bin_dir to your PATH." ;;
esac
echo
echo "Next:"
echo "  tocapu install    add the server to the agents found on this machine"
echo "  tocapu doctor     show the language servers and the agents' entries"
