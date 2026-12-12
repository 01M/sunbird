# Runs `sigscan check` on Discord's newest canary build for each desktop platform and prints
# which locators miss, so a port starts from the few causes one canary build adds.
#
#   nu nix/canary.nu --sigscan <sigscan> [--unpacked <dir>] [--previous <dir>]
#
# Without --unpacked each package is downloaded from Discord's updater into a temporary
# directory, checked against the manifest's SHA-256 and unpacked there. --unpacked reads
# <dir>/<platform>/ instead, a package's files/ already unpacked. --previous points at the same
# layout for the build the locators last passed on, which `sigscan match` maps the misses from.
# Exits 1 when any locator misses on any platform.

const MANIFEST = "https://discord.com/api/updates/distributions/phoenix/manifests/latest"
const UPDATER = "https://canary.dl2.discordapp.net/distro/phoenix/canary/"
const PLATFORMS = [
   [name platform arch];
   [linux-x64 linux x64]
   [win-x64 win x64]
   [win-arm64 win arm64]
   [osx-arm64 osx arm64]
   [osx-x64 osx x64]
]

def newest [target: record] {
   let full = http get $"($MANIFEST)?channel=canary&platform=($target.platform)&arch=($target.arch)"
   | get full
   {
      version: ($full.host_version | str join ".")
      url: $full.url
      sha256: $full.package_sha256
   }
}

# A package is a brotli-compressed tar whose files/ is the app.
def fetch [build: record, dir: path] {
   if not ($build.url | str starts-with $UPDATER) {
      error make {msg: $"($build.url) is not Discord's canary updater"}
   }
   let package = $dir | path join package.distro
   http get --raw $build.url | save --raw $package
   let sha = ^sha256sum $package | split row " " | first
   if $sha != $build.sha256 {
      error make {msg: $"($build.url) has SHA-256 ($sha), the manifest says ($build.sha256)"}
   }
   ^brotli -dc $package | ^tar -x -C $dir files
   rm $package
   $dir | path join files
}

# The app's executable: the binary behind Linux's launcher script, the one discord-packaging.json
# names on Windows, and the bundle's executable on macOS, named like the bundle.
def executable [files: path, platform: string] {
   match $platform {
      linux => ($files | path join bin discord-phoenix)
      win => {
         let packaging = open ($files | path join discord-packaging.json)
         $files | path join $packaging.runtime_executable
      }
      osx => {
         let bundle = glob ($files | path join "*.app") | first
         let name = $bundle | path basename | str replace -r '\.app$' ''
         $bundle | path join Contents MacOS $name
      }
   }
}

# The misses `sigscan check` prints, `MISS  <locator>  <reason>`.
def misses [sigscan: path, exe: path] {
   ^$sigscan $exe check
   | complete
   | get stdout
   | lines
   | where ($it | str starts-with "MISS")
   | parse -r '^MISS\s+(?<locator>.+?)\s{2,}(?<reason>.*)$'
}

def main [
   --sigscan: path # sigscan built from the commit under test
   --unpacked: path # read <dir>/<platform>/ in place of downloading
   --previous: path # the last passing build, laid out like --unpacked, for match proposals
] {
   let scratch = mktemp -d
   let results = $PLATFORMS | each {|target|
      let dir = $scratch | path join $target.name
      let found = if $unpacked != null {
         let files = $unpacked | path join $target.name
         {label: $files, files: $files}
      } else {
         let build = newest $target
         mkdir $dir
         {label: $build.version, files: (fetch $build $dir)}
      }
      let exe = executable $found.files $target.platform
      let missed = misses $sigscan $exe
      print $"($target.name) ($found.label): ($missed | length) missed"
      $missed | each {|miss| print $"  ($miss.locator): ($miss.reason)" } | ignore
      if $previous != null and not ($missed | is-empty) {
         let old = executable ($previous | path join $target.name) $target.platform
         print (^$sigscan match $old $exe | complete | get stdout)
      }
      rm -rf $dir
      {platform: $target.name, missed: ($missed | length)}
   }
   rm -r $scratch
   print ($results | table)
   if ($results | any {|result| $result.missed > 0 }) { exit 1 }
}
