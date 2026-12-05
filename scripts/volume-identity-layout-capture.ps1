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
if (-not $process.Count) { throw 'Start the existing minimal v13 client first.' }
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

# Focused static capture of participant key construction and matching.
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

# Read code only. No observers, calls into native functions, or live heap reads.
# The shared constructor argument and first nested key word may be a
# length/discriminant rather than identity. Inspect actual data flow.
$functions=[System.Collections.Generic.List[object]]::new()
$windows=[System.Collections.Generic.List[object]]::new()
$issues=[System.Collections.Generic.List[object]]::new()
$output=Join-Path (Get-Location) 'volume-identity-layout-capture.json'
function Save-Report {
    [ordered]@{
        build=2383;validatedCall=$check.code[0]
        functions=$functions.ToArray();windows=$windows.ToArray();issues=$issues.ToArray()
        limitations='Static build-2383 code only. No live object or pointer contents. Function entry/bounds from native.fn; unknown leaf bodies and capped bodies are incomplete. Selected instruction windows may extend beyond a branch; verify control flow before interpreting. No identity or ABI proof from this capture alone.'
    } | ConvertTo-Json -Depth 30 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
foreach($pair in @(@{site='+0xb5b65e6';target=0xfae7210},@{site='+0x59cc23e';target=0x6067f70})){
    $line=(Invoke-NativeJson "({code:phoenix.native.dis('$($pair.site)',1)})").code[0]
    $m=[regex]::Match($line,'\bcall\s+([0-9a-f]{8,16})h\b','IgnoreCase')
    if(-not $m.Success -or ((Get-Address $m.Groups[1].Value)-$base) -ne $pair.target){throw "Unexpected call at $($pair.site)"}
}
$roots=@(
    @{at='+0x86b2a10';why='Gain command constructor; copy and key layout';cap=300},
    @{at='+0x6d28060';why='Constructor helper; argument and allocation semantics';cap=900},
    @{at='+0x7040c50';why='Participant lookup hash helper';cap=700},
    @{at='+0x677e629';why='Participant matching helper';cap=500},
    @{at='+0xfbfb830';why='Associated audio object lookup';cap=500},
    @{at='+0x6067f70';why='Native-map key consumption';cap=500},
    @{at='+0x59cc200';why='Default volume map callback and captured key';cap=500},
    @{at='+0x8b2bb90';why='Earlier task key construction';cap=300}
)
foreach($r in $roots){
    try{
        $f=Get-Function $r.at $r.cap
        $f.purpose=$r.why
        $functions.Add($f)
    } catch {$issues.Add(@{at=$r.at;stage='function';error=$_.Exception.Message})}
    Save-Report
}
$sites=@(
    @{at='+0x8b2b8a8';count=12;why='Task subtype argument extraction'},
    @{at='+0xe2c7470';count=18;why='Gain wrapper and tail call'},
    @{at='+0xfae818c';count=55;why='Nested 0xb key extraction and participant matching'},
    @{at='+0xfae985c';count=23;why='Matched entry and final gain setter'},
    @{at='+0xfaeaf30';count=12;why='Second gain call context, continuation only'}
)
foreach($r in $sites){
    try{
        $code=$null
        foreach($count in @($r.count,[Math]::Min(30,$r.count),[Math]::Min(12,$r.count)) | Select-Object -Unique){
            try{$code=(Invoke-NativeJson "({code:phoenix.native.dis('$($r.at)',$count)})").code;break}
            catch{if($_.Exception.Message -notmatch 'interrupted'){throw}}
        }
        if(-not $code){throw 'Instruction window unavailable'}
        $windows.Add(@{at=$r.at;purpose=$r.why;requested=$r.count;code=$code})
    }catch{$issues.Add(@{at=$r.at;stage='window';error=$_.Exception.Message})}
    Save-Report
}
Write-Host "Report: $output"
