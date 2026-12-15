#!/bin/sh
# Install or update tocapu on macOS. Running it again is the update (docs/DESIGN.md 7.3).
#   TOCAPU_RELEASE_URL  where the archives are: a URL or a local folder (required until the project has a
#                       public repository)
#   TOCAPU_BIN_DIR      where tocapu goes; default ~/.local/bin
# Not run on a Mac yet.
set -eu

base=${TOCAPU_RELEASE_URL:?Set TOCAPU_RELEASE_URL to the folder or URL that holds the release archives.}
bin_dir=${TOCAPU_BIN_DIR:-$HOME/.local/bin}
case "$(uname -s)-$(uname -m)" in
    Darwin-arm64) target=aarch64-apple-darwin ;;
    Darwin-x86_64) target=x86_64-apple-darwin ;;
    *) echo "No release for $(uname -s) $(uname -m)." >&2; exit 1 ;;
esac
asset=tocapu-$target.tar.gz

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
