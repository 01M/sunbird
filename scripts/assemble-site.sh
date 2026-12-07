#!/bin/sh
# Assembles what GitHub Pages serves at assets.sunbird.tools from GitHub
# Releases: the latest release's site.tar.gz at the root (stable) and the
# prerelease-build release's under prerelease/, each beside its archive,
# which sunbird-tools/site builds from.
#
#   sh scripts/assemble-site.sh <dist>
#
# The latest release must be a published v* release holding an archive, or
# nothing deploys. Without a prerelease-build release stable deploys alone.
# Releases are read with gh (GH_TOKEN) from GITHUB_REPOSITORY, so a fake gh
# early on PATH runs this offline.
set -eu

dist=${1:-}
repo=${GITHUB_REPOSITORY:-sunbird-tools/sunbird}
[ -n "$dist" ] || { echo "usage: $0 <dist>" >&2; exit 1; }
fields='[.tag_name, .draft, .prerelease, any(.assets[]; .name == "site.tar.gz")] | map(tostring) | @tsv'

# The Windows launcher updates itself from releases/latest, so it must stay a
# stable release, and a release still in draft never deploys.
line=$(gh api "repos/$repo/releases/latest" --jq "$fields")
tab=$(printf '\t')
IFS=$tab read -r latest draft prerel has <<EOF
$line
EOF
case $latest in
   v*) ;;
   *)
      echo "releases/latest is $latest, which the Windows launcher would update from" >&2
      exit 1
      ;;
esac
if [ "$draft" != false ] || [ "$prerel" != false ]; then
   echo "releases/latest ($latest) is a draft or a prerelease" >&2
   exit 1
fi
if [ "$has" != true ]; then
   echo "$latest has no site.tar.gz yet, so stable would be lost" >&2
   exit 1
fi

# Listed first, so a failed request fails here rather than reading as no release.
releases=$(gh api --paginate "repos/$repo/releases?per_page=100" --jq ".[] | $fields")
pre=$(printf '%s\n' "$releases" | awk -F '\t' '$1 == "prerelease-build" { print $4; exit }')
case $pre in
   '') echo "There is no prerelease-build release yet, deploying stable alone." ;;
   true) pre='prerelease-build' ;;
   *)
      echo "The prerelease-build release has no site.tar.gz, so prerelease would be lost" >&2
      exit 1
      ;;
esac

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# Downloads a release's archive into $work/<tag> beside its named members.
fetch() {
   mkdir "$work/$1"
   gh release download "$1" --repo "$repo" --pattern site.tar.gz --dir "$work/$1"
   # Named members only, so a stray path in the archive goes nowhere.
   tar xzf "$work/$1/site.tar.gz" -C "$work/$1" pkg plugins version.json
   grep -q '"loader"' "$work/$1/version.json" || {
      echo "$1's site.tar.gz has no loader in its version.json" >&2
      exit 1
   }
}
fetch "$latest"
stable=$work/$latest
prerelease=
if [ -n "$pre" ]; then
   fetch "$pre"
   prerelease=$work/$pre
fi

rm -rf "$dist"
mkdir -p "$dist"
touch "$dist/.nojekyll"
cp -R "$stable/pkg" "$stable/plugins" "$stable/version.json" "$stable/site.tar.gz" "$dist/"
if [ -n "$prerelease" ]; then
   mkdir "$dist/prerelease"
   cp -R "$prerelease/pkg" "$prerelease/plugins" "$prerelease/version.json" \
      "$prerelease/site.tar.gz" "$dist/prerelease/"
fi
echo "Assembled stable from $latest${pre:+ and prerelease from $pre} in $dist"
