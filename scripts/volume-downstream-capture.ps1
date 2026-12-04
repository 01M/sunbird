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
if (-not $process.Count) { throw 'Start the existing v8 test client first.' }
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

# Each eval performs at most one short native operation. Traverse and
# analyze in PowerShell, not inside Sunbird's time-limited JS interpreter.
function Get-Address([string]$Value) {
    return [Convert]::ToInt64(($Value -replace '^\+?0x','' -replace 'h$',''),16)
}
function Get-Rva([long]$Value) { '+0x{0:x}' -f $Value }
function Get-LineAddress([string]$Line) {
    Get-Address (($Line -split '\s+',2)[0])
}

$baseText = (Invoke-NativeJson '({base:phoenix.native.base})').base
$base = Get-Address $baseText
$check = (Invoke-NativeJson '({code:phoenix.native.dis("+0x8b16024",1)})').code[0]
$m = [regex]::Match($check,'\bcall\s+([0-9a-f]{8,16})h\b','IgnoreCase')
if(-not $m.Success -or ((Get-Address $m.Groups[1].Value)-$base) -ne 0x8b2bb90){throw "Address arithmetic validation failed: $baseText / $check"}
$roots = @('+0xaf8d06b','+0x8b2bb90')
$queue = [System.Collections.Generic.Queue[object]]::new()
$scheduled = [System.Collections.Generic.HashSet[string]]::new()
$seen = [System.Collections.Generic.HashSet[string]]::new()
$results = [System.Collections.Generic.List[object]]::new()
$edges = [System.Collections.Generic.List[object]]::new()
$issues = [System.Collections.Generic.List[object]]::new()
$constantCache = @{}
foreach ($at in $roots) {
    $queue.Enqueue(@{at=$at;depth=0})
    [void]$scheduled.Add($at)
}
$budget = 12000
$output = Join-Path (Get-Location) 'volume-downstream-capture.json'
function Save-Report {
    $report = [ordered]@{
        roots=$roots
        functions=$results.ToArray()
        edges=$edges.ToArray()
        pending=$queue.ToArray()
        issues=$issues.ToArray()
        remainingBudget=$budget
        limitations='Bounded static decode only; float-nearby call ranking is heuristic. No runtime execution, mutation, target identity, or gain proof. Failed or truncated functions are explicitly marked.'
    }
    $report | ConvertTo-Json -Depth 30 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}

while ($queue.Count -gt 0 -and $results.Count -lt 28 -and $budget -gt 0) {
    $job = $queue.Dequeue()
    $at = [string]$job.at
    $depth = [int]$job.depth
    Write-Host ('Function {0}/28: {1} (depth {2})' -f ($results.Count+1),$at,$depth)
    try {
        $bounds = Invoke-NativeJson "phoenix.native.fn('$at') || null"
        $known = $null -ne $bounds -and $bounds.Count -eq 2
        $start = if ($known) { [string]$bounds[0] } else { $at }
        if (-not $seen.Add($start)) { continue }
        $begin = Get-Address $start
        $end = if ($known) { Get-Address $bounds[1] } else { [long]::MaxValue }
        $cursor = $begin
        $code = [System.Collections.Generic.List[string]]::new()
        $complete = $false
        $decodeError = $null
        $cap = [Math]::Min($budget, $(if($depth -eq 0){8000}elseif($depth -eq 1){2000}else{1000}))
        while ($cursor -lt $end -and $code.Count -lt $cap) {
            $requestAt = Get-Rva $cursor
            $count = if($known){[Math]::Min(150,$cap-$code.Count+1)}else{12}
            $chunk = $null
            # Interruption of a single read can be retried with a smaller
            # request. Any other error is retained rather than hidden.
            foreach ($size in @($count, [Math]::Min($count,50), [Math]::Min($count,12)) | Select-Object -Unique) {
                try {
                    $chunk = Invoke-NativeJson "phoenix.native.dis('$requestAt',$size)"
                    $decodeError = $null
                    break
                } catch {
                    $decodeError = $_.Exception.Message
                    if ($decodeError -notmatch 'interrupted') { break }
                }
            }
            if ($decodeError -or -not $chunk -or $chunk.Count -eq 0) { break }
            $lines = @($chunk | Where-Object { (Get-LineAddress $_) -lt $end })
            if (-not $known) {
                foreach($line in $lines){$code.Add($line)}
                break
            }
            if ($lines.Count -lt $chunk.Count) {
                foreach($line in $lines){$code.Add($line)}
                $complete = $true
                break
            }
            $last = Get-LineAddress $lines[-1]
            if ($last -le $cursor) {
                $decodeError = 'No forward progress in disassembly'
                break
            }
            # Last instruction becomes first of next chunk, not a byte guess.
            for($i=0;$i -lt $lines.Count-1;$i++){$code.Add($lines[$i])}
            $cursor = $last
        }
        $budget -= $code.Count
        $calls = [System.Collections.Generic.List[object]]::new()
        $hints = [System.Collections.Generic.List[string]]::new()
        $constants = [System.Collections.Generic.List[object]]::new()
        for($i=0;$i -lt $code.Count;$i++){
            $l = $code[$i]
            $scalar = $l -match '\b(?:minss|maxss|minsd|maxsd|mulss|mulsd|divss|divsd|ucomiss|comiss|cvtss2sd|cvtsd2ss)\b'
            if($scalar){$hints.Add($l)}
            if(($scalar -or $l -match '\bmovs[sd]\s+xmm\d+,\[') -and $l -match '\[([0-9a-f]{8,16})h\]'){
                $dst = (Get-Address $Matches[1]) - $base
                if($dst -ge 0 -and $dst -lt 0x20000000){
                    $size = if($l -match '\b(?:movsd|minsd|maxsd|mulsd|divsd)\b'){8}else{4}
                    $rva = Get-Rva $dst
                    $key = "$rva/$size"
                    if(-not $constantCache.ContainsKey($key)){
                        try {
                            $raw = (Invoke-NativeJson "({raw:phoenix.native.read('$rva',$size)})").raw
                            $bytes = [byte[]]($raw.Trim() -split '\s+' | ForEach-Object {[Convert]::ToByte($_,16)})
                            if($bytes.Length -ne $size){throw 'Unexpected constant length'}
                            $value = if($size -eq 8){[BitConverter]::ToDouble($bytes,0)}else{[BitConverter]::ToSingle($bytes,0)}
                            $constantCache[$key] = @{raw=$raw;value=if([double]::IsFinite($value)){$value}else{$null}}
                        } catch {
                            $constantCache[$key] = @{raw=$null;value=$null;error=$_.Exception.Message}
                        }
                    }
                    $c = $constantCache[$key]
                    $constants.Add(@{site=($l -split '\s+',2)[0];at=$rva;raw=$c.raw;value=$c.value;error=$c.error})
                }
            }
            if($l -notmatch '^\+0x[0-9a-f]+\s+(call|jmp)\s+(?:short\s+)?([0-9a-f]{8,16})h\b'){continue}
            $kind = $Matches[1]
            $dst = (Get-Address $Matches[2]) - $base
            if($dst -lt 0 -or $dst -ge 0x20000000){continue}
            if($kind -eq 'jmp' -and $dst -ge $begin -and $dst -lt $end){continue}
            $target = Get-Rva $dst
            $context = @($code.GetRange([Math]::Max(0,$i-12), [Math]::Min($code.Count-1,$i+2)-[Math]::Max(0,$i-12)+1))
            $float = [bool]($context -match '\b(?:movss|movaps\s+xmm[0-3],xmm[4-9]|movd\s+xmm|mulss|divss|minss|maxss|cvtss2sd)\b')
            $site = ($l -split '\s+',2)[0]
            $calls.Add(@{site=$site;target=$target;kind=$kind;floatNearby=$float;context=$context})
            $edges.Add(@{from=$start;to=$target;site=$site;depth=$depth;floatNearby=$float})
        }
        $refs = $null
        if($depth -eq 0){
            try { $refs = Invoke-NativeJson "phoenix.native.refs('$start')" }
            catch { $issues.Add(@{at=$start;stage='refs';error=$_.Exception.Message}) }
        }
        $results.Add(@{at=$start;depth=$depth;bounds=$bounds;complete=$complete;code=$code.ToArray();calls=$calls.ToArray();hints=$hints.ToArray();constants=$constants.ToArray();refs=$refs;decodeError=$decodeError})
        if($depth -lt 2){
            foreach($call in ($calls | Sort-Object -Property @{Expression={$_.floatNearby};Descending=$true})){
                if($depth -eq 1 -and -not $call.floatNearby){continue}
                if($scheduled.Add([string]$call.target)){
                    $queue.Enqueue(@{at=$call.target;depth=$depth+1})
                }
            }
        }
        Write-Host ('  {0} instructions; complete={1}' -f $code.Count,$complete)
    } catch {
        $issues.Add(@{at=$at;stage='function';error=$_.Exception.Message})
        Write-Warning "Skipped $at : $($_.Exception.Message)"
    }
    Save-Report
}
Save-Report
Write-Host "Report: $output"
