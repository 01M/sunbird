# VolumeBooster research: build 2383 only. No gain changes or updates.
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$root = Join-Path $env:LOCALAPPDATA 'DiscordPhoenix'
$exe = Join-Path $root 'app\Discord.exe'
$expected = '2A88FBC673A73937C3995C189B8127B3477AFEE468479BBF14D9C30D1E0A2945'
if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ne $expected) {
    throw 'Unexpected Phoenix executable. Do not reuse build-specific addresses.'
}
$process = @(Get-Process -Name Discord -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -eq $exe })
if (-not $process.Count) { throw 'Start the existing v10 test client first.' }
$tokenFile = Join-Path $root 'sunbird-volume-boost-v5\debug-shell-token'
$headers = @{ 'X-Sunbird-Token' = (Get-Content -LiteralPath $tokenFile -Raw).Trim() }
$endpoint = 'http://127.0.0.1:4242'
function Invoke-Native([string]$Code) {
    (Invoke-WebRequest -Uri "$endpoint/eval" -Method Post -Headers $headers -ContentType 'text/plain; charset=utf-8' -Body $Code -TimeoutSec 120).Content
}
function Invoke-NativeJson([string]$Code) {
    $result = Invoke-Native "JSON.stringify(($Code))"
    $decoded = ConvertFrom-Json -InputObject $result -Depth 30 -NoEnumerate
    if ($decoded -is [string]) {
        $decoded = ConvertFrom-Json -InputObject $decoded -Depth 30 -NoEnumerate
    }
    return ,$decoded
}

# Focused read-only capture of the next native command (tag 0x3e).
# Wrap scalar strings in objects to prevent accidental hex JSON coercion.
function Get-Address([string]$Value) {
    if($Value -notmatch '^(?:\+?0x)?[0-9a-f]+h?$'){throw "Invalid hex address: $Value"}
    [Convert]::ToInt64(($Value -replace '^\+?0x','' -replace 'h$',''),16)
}
function Get-Rva([long]$Value) { '+0x{0:x}' -f $Value }
function Get-LineAddress([string]$Line) { Get-Address (($Line -split '\s+',2)[0]) }
$baseText = (Invoke-NativeJson '({base:phoenix.native.base})').base
$base = Get-Address $baseText
$check = Invoke-NativeJson '({code:phoenix.native.dis("+0x8b16024",1)})'
$match = [regex]::Match($check.code[0],'\bcall\s+([0-9a-f]{8,16})h\b','IgnoreCase')
if(-not $match.Success -or ((Get-Address $match.Groups[1].Value)-$base) -ne 0x8b2bb90){
    throw "Address arithmetic validation failed: base=$baseText; instruction=$($check.code[0])"
}
function Get-Function([string]$At,[int]$Cap=2500) {
    Write-Host "Reading $At"
    $bounds = (Invoke-NativeJson "({bounds:phoenix.native.fn('$At')||null})").bounds
    $known = $null -ne $bounds -and $bounds.Count -eq 2
    $start = if($known){[string]$bounds[0]}else{$At}
    $cursor = Get-Address $start
    $end = if($known){Get-Address $bounds[1]}else{[long]::MaxValue}
    $code = [System.Collections.Generic.List[string]]::new()
    $complete=$false
    $issue=$null
    while($cursor -lt $end -and $code.Count -lt $Cap){
        $rva=Get-Rva $cursor
        $chunk=$null
        $count=if($known){[Math]::Min(100,$Cap-$code.Count+1)}else{12}
        foreach($size in @($count, [Math]::Min(30,$count), [Math]::Min(12,$count)) | Select-Object -Unique){
            try {
                $chunk=(Invoke-NativeJson "({code:phoenix.native.dis('$rva',$size)})").code
                $issue=$null
                break
            } catch {
                $issue=$_.Exception.Message
                if($issue -notmatch 'interrupted'){break}
            }
        }
        if($issue -or -not $chunk){break}
        $lines=@($chunk | Where-Object {(Get-LineAddress $_) -lt $end})
        if(-not $known -or $lines.Count -lt $chunk.Count){
            foreach($line in $lines){$code.Add($line)}
            $complete=$known
            break
        }
        $last=Get-LineAddress $lines[-1]
        if($last -le $cursor){$issue='No forward progress';break}
        for($i=0;$i -lt $lines.Count-1;$i++){$code.Add($lines[$i])}
        $cursor=$last
    }
    [ordered]@{at=$start;bounds=$bounds;complete=$complete;code=$code.ToArray();issue=$issue}
}
# Find the complementary receiver by queue geometry rather than following
# the allocation / memcpy / wake helpers. No hooks or gain changes.
$output=Join-Path (Get-Location) 'volume-engine-receiver-capture.json'
$scans=[System.Collections.Generic.List[object]]::new()
$issues=[System.Collections.Generic.List[object]]::new()
$functions=[System.Collections.Generic.List[object]]::new()
$candidates=@{}
$selected=@()
function Save-Report {
    [ordered]@{
        validatedCall=$check.code[0];scans=$scans.ToArray()
        candidates=@($candidates.Values | Sort-Object -Property score -Descending)
        selected=$selected;functions=$functions.ToArray();issues=$issues.ToArray()
        limitations='Static signatures and heuristic ranking only. Scan results capped by native API at 64; no dynamic consumer or audio effect confirmed. No hooks, mutation, heap reads or audio capture.'
    } | ConvertTo-Json -Depth 30 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
$patterns=@(
    @{label='stride';bytes='69 ?? B8 01 00 00';weight=4},
    @{label='copy';bytes='41 B8 B8 01 00 00';weight=2},
    @{label='block base';bytes='48 8B ?? 00 37 00 00';weight=2},
    @{label='ready word';bytes='48 8D ?? 10 37 00 00';weight=3},
    @{label='next block';bytes='48 8B ?? 08 37 00 00';weight=2}
)
# Broad displacement patterns may saturate the result limit. Prefer the
# rarer stride and copy signatures; inspect whole candidate body for geometry.
foreach($p in $patterns){
    Write-Host "Scanning $($p.label)"
    try{
        $hits=@((Invoke-NativeJson "({hits:phoenix.native.scan('$($p.bytes)')})").hits)
        $scans.Add(@{label=$p.label;pattern=$p.bytes;hits=$hits;possiblyTruncated=$hits.Count -ge 64})
        foreach($at in $hits){
            try{
                $bounds=(Invoke-NativeJson "({bounds:phoenix.native.fn('$at')||null})").bounds
                if(-not $bounds -or $bounds.Count -ne 2){continue}
                $start=[string]$bounds[0]
                if(-not $candidates.ContainsKey($start)){
                    $candidates[$start]=@{at=$start;bounds=$bounds;score=0;labels=@();sites=@()}
                }
                $c=$candidates[$start]
                if($p.label -notin $c.labels){$c.labels+=@($p.label);$c.score+=$p.weight}
                $c.sites+=@(@{label=$p.label;at=$at})
            }catch{$issues.Add(@{stage='bounds';at=$at;error=$_.Exception.Message})}
        }
    }catch{$issues.Add(@{stage='scan';label=$p.label;error=$_.Exception.Message})}
    Save-Report
}
# The known sender is a useful positive control but not the receiver.
# Rank stride/copy candidates first, not weak displacement-only matches.
$selected=@($candidates.Values | Where-Object {
    $_.at -ne '+0xfb7df20' -and ('stride' -in $_.labels -or 'copy' -in $_.labels -or @($_.labels | Where-Object {$_ -in 'block base','ready word','next block'}).Count -ge 2)
} | Sort-Object -Property @{Expression={$_.score};Descending=$true},at | Select-Object -First 16)
foreach($candidate in $selected){
    try{
        $f=Get-Function $candidate.at 1000
        $f.geometry=[ordered]@{
            stride=@($f.code -match '\bimul\b.*1B8h')
            ready=@($f.code -match '\b3710h\b')
            block=@($f.code -match '\b3700h\b')
            next=@($f.code -match '\b3708h\b')
            copy=@($f.code -match '\bmov\s+r8d,1B8h\b')
            bitmap=@($f.code -match '\b(?:bt|bts|btr|test|shr|shl|and|or)\b')
        }
        # The \b before a displacement preceded by "+" is valid; leading
        # zeros are allowed by the separate fallback below.
        $f.geometry.ready=@($f.code -match '\+0?3710h\b')
        $f.geometry.block=@($f.code -match '\+0?3700h\b')
        $f.geometry.next=@($f.code -match '\+0?3708h\b')
        if($f.geometry.ready.Count -or $f.geometry.block.Count -or $f.geometry.next.Count){
            try{$f.refs=(Invoke-NativeJson "({refs:phoenix.native.refs('$($f.at)')})").refs}
            catch{$issues.Add(@{stage='refs';at=$f.at;error=$_.Exception.Message})}
        }
        $functions.Add($f)
    }catch{$issues.Add(@{stage='decode';at=$candidate.at;error=$_.Exception.Message})}
    Save-Report
}
# Exact command text reference found in prior report. Capture its parent
# independently, to test whether it is Debug formatting or real dispatch.
try{
    $f=Get-Function '+0xb597710' 2000
    $f.refs=(Invoke-NativeJson "({refs:phoenix.native.refs('$($f.at)')})").refs
    $functions.Add($f)
}catch{$issues.Add(@{stage='name reference';error=$_.Exception.Message})}
Save-Report
Write-Host "Report: $output"
