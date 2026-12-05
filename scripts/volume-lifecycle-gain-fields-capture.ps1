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
# Search scalar field accesses, not global float constants. A hit is not
# identity or ownership evidence. Instruction windows and function bounds
# are recorded separately, including hits with no unwind metadata.
$scans=[System.Collections.Generic.List[object]]::new()
$functions=[System.Collections.Generic.List[object]]::new()
$issues=[System.Collections.Generic.List[object]]::new()
$candidates=@{}
$runId=[guid]::NewGuid().ToString('N').Substring(0,8)
$output=Join-Path (Get-Location) "volume-lifecycle-gain-fields-v1-$runId.json"
function Save-Report {
    [ordered]@{
        build=2383;captureRevision=1;positiveControl=$control;scans=$scans.ToArray()
        candidates=@($candidates.Values | Sort-Object at);functions=$functions.ToArray();issues=$issues.ToArray()
        limitations='Static executable code only. Exact scalar displacement patterns miss inlining through adjusted pointers, other encodings, vector copies, and indirect writes. Scan cap and decode budget may truncate. Numeric offsets alone do not establish object type. No hooks, live objects or gain changes.'
    } | ConvertTo-Json -Depth 30 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
$control=(Invoke-NativeJson '({code:phoenix.native.dis("+0xfc827b0",7)})').code
if(-not ($control -match '^\+0xfc827b7\s+movss\s+\[rcx\+2A0h\],xmm1$') -or -not ($control -match '^\+0xfc827c7\s+movss\s+\[rcx\+298h\],xmm1$')){
    throw 'Known gain setter bytes differ; stop.'
}
$patterns=@(
    @{label='gain-sse-store';bytes='F3 0F 11 ?? A0 02 00 00';field='2A0';weight=4},
    @{label='gain-sse-rex-store';bytes='F3 ?? 0F 11 ?? A0 02 00 00';field='2A0';weight=4},
    @{label='product-sse-store';bytes='F3 0F 11 ?? 98 02 00 00';field='298';weight=4},
    @{label='product-sse-rex-store';bytes='F3 ?? 0F 11 ?? 98 02 00 00';field='298';weight=4},
    @{label='factor-sse-store';bytes='F3 0F 11 ?? A4 02 00 00';field='2A4';weight=3},
    @{label='factor-sse-rex-store';bytes='F3 ?? 0F 11 ?? A4 02 00 00';field='2A4';weight=3},
    @{label='gain-immediate-store';bytes='C7 ?? A0 02 00 00';field='2A0';weight=2},
    @{label='product-immediate-store';bytes='C7 ?? 98 02 00 00';field='298';weight=2},
    @{label='factor-immediate-store';bytes='C7 ?? A4 02 00 00';field='2A4';weight=2}
)
foreach($p in $patterns){
    Write-Host "Scanning $($p.label)"
    $sites=[System.Collections.Generic.List[object]]::new()
    try{
        $hits=@((Invoke-NativeJson "({hits:phoenix.native.scan('$($p.bytes)')})").hits)
        foreach($at in $hits){
            try{
                $line=(Invoke-NativeJson "({code:phoenix.native.dis('$at',1)})").code[0]
                $valid=$line -match ('\b(?:movss|mov)\s+(?:dword ptr )?\[[^\]]+\+0?'+$p.field+'h\],')
                $sites.Add(@{at=$at;code=$line;matchesField=[bool]$valid})
                if(-not $valid){continue}
                $bounds=(Invoke-NativeJson "({bounds:phoenix.native.fn('$at')||null})").bounds
                $start=if($bounds -and $bounds.Count -eq 2){[string]$bounds[0]}else{[string]$at}
                if(-not $candidates.ContainsKey($start)){
                    $candidates[$start]=@{at=$start;bounds=$bounds;score=0;fields=@();sites=@()}
                }
                $candidate=$candidates[$start]
                if($p.field -notin $candidate.fields){$candidate.fields+=@($p.field);$candidate.score+=$p.weight}
                if($at -notin @($candidate.sites | ForEach-Object at)){
                    $candidate.sites+=@(@{at=$at;code=$line;field=$p.field})
                }
            }catch{$issues.Add(@{stage='site';at=$at;error=$_.Exception.Message})}
        }
        $scans.Add(@{label=$p.label;pattern=$p.bytes;hits=$hits;possiblyTruncated=$hits.Count -ge 64;sites=$sites.ToArray()})
    }catch{$issues.Add(@{stage='scan';label=$p.label;error=$_.Exception.Message})}
    Save-Report
}
# Prefer a function touching multiple gain-related offsets, but preserve
# every candidate in the report. A cap is not evidence of absence.
$selected=@($candidates.Values | Sort-Object @{Expression={$_.fields.Count};Descending=$true},@{Expression={$_.score};Descending=$true},at | Select-Object -First 12)
foreach($candidate in $selected){
    try{
        $f=Get-Function $candidate.at 1100
        $f.purpose='Scalar field store candidate'
        $f.sites=$candidate.sites
        $f.fieldWindows=@()
        foreach($site in @($candidate.sites | Select-Object -First 8)){
            $f.fieldWindows+=@(@{at=$site.at;code=(Invoke-NativeJson "({code:phoenix.native.dis('$($site.at)',12)})").code})
        }
        try{$f.refs=(Invoke-NativeJson "({refs:phoenix.native.refs('$($f.at)')})").refs}
        catch{$issues.Add(@{at=$f.at;stage='refs';error=$_.Exception.Message})}
        $functions.Add($f)
    }catch{$issues.Add(@{at=$candidate.at;stage='decode';error=$_.Exception.Message})}
    Save-Report
}
# Independent exact callers of the verified associated-object lookup,
# from archive 029. Unlike the two scope-hooked call sites, these are
# unmodified in lifecycle mode.
foreach($r in @(
    @{site='+0xfaf3418';body='+0xfaf3390';cap=900},
    @{site='+0xfae1e42';body='+0xfae1c20';cap=3200},
    @{site='+0xfaafae1';body='+0xfaafab0';cap=500}
)){
    try{
        $line=(Invoke-NativeJson "({code:phoenix.native.dis('$($r.site)',1)})").code[0]
        $m=[regex]::Match($line,'\bcall\s+([0-9a-f]{8,16})h\b','IgnoreCase')
        if(-not $m.Success -or ((Get-Address $m.Groups[1].Value)-$base) -ne 0xfbfb830){throw "Unexpected lookup at $($r.site)"}
        $f=Get-Function $r.body $r.cap
        $f.purpose='Independent known audio lookup caller'
        $f.validatedCall=$line
        $f.refs=(Invoke-NativeJson "({refs:phoenix.native.refs('$($f.at)')})").refs
        $functions.Add($f)
    }catch{$issues.Add(@{at=$r.site;stage='lookup-caller';error=$_.Exception.Message})}
    Save-Report
}
Save-Report
Write-Host "Report: $output"
