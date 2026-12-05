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
if (-not $process.Count) { throw 'Start the existing stock-only lifecycle client first.' }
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

# Focused static capture of participant initialization and reapplication candidates.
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

# Do not validate the live dispatcher CALL itself: the lifecycle build
# intentionally redirects it. These selected helper calls are unmodified.
$ready=(Invoke-NativeJson '({ready:typeof phoenix.native.volumeScopeLifecycleReady==="function" && phoenix.native.volumeScopeLifecycleReady() && typeof phoenix.native.volumeScopeActiveRevision==="undefined"})').ready
if(-not $ready){throw 'Use the existing stock-only lifecycle build.'}
$roots=@(
    @{site='+0xfaeae03';target=0xa99ae90;why='Tag 9 participant lookup candidate; null result branches to initialization';cap=900},
    @{site='+0xfaeb9b9';target=0xfaf30b0;why='Tag 9 new-entry branch copies the command record';cap=800},
    @{site='+0xfaeb9e2';target=0xfac0cf0;why='Tag 9 new-entry branch keyed helper';cap=900},
    @{site='+0xfaebc65';target=0xfae6900;why='Common tag 9 continuation; receives connection, record and context';cap=1800},
    @{site='+0xfaebc87';target=0xce10310;why='Common tag 9 continuation; map/record helper';cap=1000}
)
$functions=[System.Collections.Generic.List[object]]::new()
$issues=[System.Collections.Generic.List[object]]::new()
$checks=[System.Collections.Generic.List[object]]::new()
$runId=[guid]::NewGuid().ToString('N').Substring(0,8)
$output=Join-Path (Get-Location) "volume-lifecycle-init-v1-$runId.json"
function Save-Report {
    [ordered]@{
        build=2383;captureRevision=1;checks=$checks.ToArray()
        functions=$functions.ToArray();issues=$issues.ToArray()
        limitations='Static executable instructions and references only. No live object or ID reads, native function invocation, new hooks or gain changes. Unwind bounds and capped/leaf captures may be incomplete. Roles and reapply semantics are hypotheses.'
    } | ConvertTo-Json -Depth 30 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
foreach($r in $roots){
    $line=(Invoke-NativeJson "({code:phoenix.native.dis('$($r.site)',1)})").code[0]
    $m=[regex]::Match($line,'\bcall\s+([0-9a-f]{8,16})h\b','IgnoreCase')
    $ok=$m.Success -and ((Get-Address $m.Groups[1].Value)-$base) -eq $r.target
    $checks.Add(@{site=$r.site;target=(Get-Rva $r.target);matches=$ok;code=$line})
    Save-Report
    if(-not $ok){throw "Unexpected helper call at $($r.site); report saved."}
}
foreach($r in $roots){
    $at=Get-Rva $r.target
    try{
        $f=Get-Function $at $r.cap
        $f.purpose=$r.why
        try{
            $f.refs=(Invoke-NativeJson "({refs:phoenix.native.refs('$at')})").refs
        }catch{$issues.Add(@{at=$at;stage='refs';error=$_.Exception.Message})}
        $functions.Add($f)
    }catch{$issues.Add(@{at=$at;stage='function';error=$_.Exception.Message})}
    Save-Report
}
Write-Host "Report: $output"
