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
# Follow the six geometry-matching candidates from the previous report.
# Use caller references of actual reader candidates, not allocator callees.
$roots=@('+0xfb805c0','+0xfb95550','+0xfb7e190','+0xfb80700','+0xfb98740','+0xfb7b190')
$functions=[System.Collections.Generic.List[object]]::new()
$callers=[System.Collections.Generic.List[object]]::new()
$issues=[System.Collections.Generic.List[object]]::new()
$seen=[System.Collections.Generic.HashSet[string]]::new()
$output=Join-Path (Get-Location) 'volume-engine-dequeue-capture.json'
function Save-Report {
    [ordered]@{
        validatedCall=$check.code[0];roots=$roots
        functions=$functions.ToArray();callers=$callers.ToArray();issues=$issues.ToArray()
        limitations='Static-only. Candidate reader classification is heuristic; references can include drop paths or be truncated. No hooks, audio data, mutation or runtime application proof.'
    } | ConvertTo-Json -Depth 30 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
function Add-Body([string]$At,[int]$Cap,[bool]$Root) {
    $f=Get-Function $At $Cap
    if(-not $seen.Add([string]$f.at)){return}
    $f.root=$Root
    $f.geometry=@($f.code -match '\+0?(?:3700|3708|3710|3718)h\b|\bimul\b.*1B8h|\bmov\s+r8d,1B8h\b')
    $f.scalar=@($f.code -match '\b(?:minss|maxss|mulss|divss|ucomiss|comiss|movss|vminss|vmaxss|vmulss)\b')
    try{$f.refs=(Invoke-NativeJson "({refs:phoenix.native.refs('$($f.at)')})").refs}
    catch{$issues.Add(@{stage='refs';at=$f.at;error=$_.Exception.Message})}
    $functions.Add($f)
    Save-Report
}
foreach($at in $roots){
    try{Add-Body $at 1800 $true}
    catch{$issues.Add(@{stage='root';at=$at;error=$_.Exception.Message});Save-Report}
}
# Rank by observed disassembly, with geometry-matching roots first.
# Always preserve caller sites, even when the parent body is too large.
$parents=[System.Collections.Generic.List[object]]::new()
$parentSet=[System.Collections.Generic.HashSet[string]]::new()
foreach($f in @($functions.ToArray() | Sort-Object -Property @{Expression={$_.geometry.Count};Descending=$true})){
    if(-not $f.refs){continue}
    foreach($r in @($f.refs.code)){
        if(-not $r.fn){continue}
        $callers.Add(@{callee=$f.at;site=$r.at;parent=$r.fn;text=$r.text})
        if($parentSet.Add([string]$r.fn) -and -not $seen.Contains([string]$r.fn)){
            $parents.Add(@{at=$r.fn;site=$r.at;callee=$f.at})
        }
    }
}
Save-Report
foreach($p in @($parents.ToArray() | Select-Object -First 10)){
    try{
        Add-Body $p.at 2200 $false
        $f=@($functions.ToArray() | Where-Object at -eq $p.at | Select-Object -First 1)
        if($f.Count -and -not ($f[0].code -match ('^'+[regex]::Escape($p.site)+'\s'))){
            $f[0].callSiteWindow=(Invoke-NativeJson "({code:phoenix.native.dis('$($p.site)',80)})").code
            $f[0].callSite=$p.site
        }
    }catch{$issues.Add(@{stage='parent';at=$p.at;error=$_.Exception.Message})}
    Save-Report
}
Save-Report
Write-Host "Report: $output"
