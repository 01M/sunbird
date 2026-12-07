#!/bin/sh
# Assembles what GitHub Pages serves at assets.sunbird.tools. A Pages deploy
# replaces the whole site, so each one carries both update channels: the one
# just built, and the other from its GitHub release.
#
#   sh scripts/assemble-site.sh <stable|prerelease> <built> <dist>
#
# <built> holds the channel's pkg/, plugins/ and version.json. Stable goes at
# the root and prerelease under prerelease/, each beside the site.tar.gz that
# sunbird-tools/site builds from and that site.yml attaches to the channel's
# release. Stable's archive comes from the newest v* release that has one (the
# latest release, unless its own deploy hasn't attached it yet), prerelease's
# from the rolling prerelease-build release. Without that release stable
# deploys alone; without any stable archive nothing deploys.
#
# Releases are read with gh (GH_TOKEN) from GITHUB_REPOSITORY, so a fake gh
# early on PATH runs this offline.
set -eu

channel=${1:-} built=${2:-} dist=${3:-}
repo=${GITHUB_REPOSITORY:-sunbird-tools/sunbird}
case $channel in
   stable) here=$dist there=$dist/prerelease ;;
   prerelease) here=$dist/prerelease there=$dist ;;
   *)
      echo "usage: $0 <stable|prerelease> <built> <dist>" >&2
      exit 1
      ;;
esac
for part in pkg plugins version.json; do
   [ -e "$built/$part" ] || { echo "$built has no $part" >&2; exit 1; }
done

# The Windows launcher updates itself from releases/latest.
latest=$(gh api "repos/$repo/releases/latest" --jq .tag_name)
case $latest in
   v*) ;;
   *)
      echo "releases/latest is $latest, which the Windows launcher would update from" >&2
      exit 1
      ;;
esac

# Newest first, one per line: tag, draft, prerelease, has site.tar.gz.
releases=$(gh api --paginate "repos/$repo/releases?per_page=100" --jq \
   '.[] | [.tag_name, .draft, .prerelease, any(.assets[]; .name == "site.tar.gz")] | map(tostring) | @tsv')
if [ "$channel" = stable ]; then
   from=$(printf '%s\n' "$releases" | awk -F '\t' '$1 == "prerelease-build" { print $4; exit }')
   case $from in
      '')
         echo "There is no prerelease-build release yet, deploying stable alone."
         from=
         ;;
      true) from=prerelease-build ;;
      *)
         echo "The prerelease-build release has no site.tar.gz, so prerelease would be lost" >&2
         exit 1
         ;;
   esac
else
   from=$(printf '%s\n' "$releases" |
      awk -F '\t' '$1 ~ /^v/ && $2 == "false" && $3 == "false" && $4 == "true" { print $1; exit }')
   if [ -z "$from" ]; then
      echo "No stable release has a site.tar.gz, so stable would be lost" >&2
      exit 1
   fi
   if [ "$from" != "$latest" ]; then
      echo "$latest has no site.tar.gz yet, taking stable from $from."
   fi
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if [ -n "$from" ]; then
   gh release download "$from" --repo "$repo" --pattern site.tar.gz --dir "$work"
   mkdir "$work/other"
   # Named members only, so a stray path in the archive goes nowhere.
   tar xzf "$work/site.tar.gz" -C "$work/other" pkg plugins version.json
   grep -q '"loader"' "$work/other/version.json" || {
      echo "$from's site.tar.gz has no loader in its version.json" >&2
      exit 1
   }
fi

rm -rf "$dist"
mkdir -p "$here"
touch "$dist/.nojekyll"
cp -R "$built/pkg" "$built/plugins" "$built/version.json" "$here/"
tar czf "$here/site.tar.gz" -C "$built" pkg plugins version.json
if [ -n "$from" ]; then
   mkdir -p "$there"
   cp -R "$work/other/pkg" "$work/other/plugins" "$work/other/version.json" "$there/"
   cp "$work/site.tar.gz" "$there/site.tar.gz"
fi
echo "Assembled $channel${from:+ with the archive from $from} in $dist"
