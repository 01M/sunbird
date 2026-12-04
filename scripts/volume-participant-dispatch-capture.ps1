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
# Inspect the connection-specific nested command dispatcher.
$roots=@('+0xfae7210')
$functions=[System.Collections.Generic.List[object]]::new()
$issues=[System.Collections.Generic.List[object]]::new()
$edges=[System.Collections.Generic.List[object]]::new()
$queue=[System.Collections.Generic.Queue[object]]::new()
$seen=[System.Collections.Generic.HashSet[string]]::new()
$scheduled=[System.Collections.Generic.HashSet[string]]::new()
$output=Join-Path (Get-Location) 'volume-participant-dispatch-capture.json'
foreach($at in $roots){
    $queue.Enqueue(@{at=$at;depth=0;sites=@()})
    [void]$scheduled.Add($at)
}
function Save-Report {
    [ordered]@{
        validatedCall=$check.code[0];roots=$roots
        functions=$functions.ToArray();edges=$edges.ToArray();pending=$queue.ToArray();issues=$issues.ToArray()
        limitations='Static-only focused connection dispatch capture; candidate paths are heuristic. Table windows are candidates, not verified discriminant cases; read widths and tag normalization require manual analysis. No hooks, mutation, audio capture or final gain proof.'
    } | ConvertTo-Json -Depth 30 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
function Read-Bytes([long]$Rva,[int]$Size){
    $at=Get-Rva $Rva
    $raw=(Invoke-NativeJson "({raw:phoenix.native.read('$at',$Size)})").raw
    $b=[byte[]]($raw.Trim() -split '\s+' | ForEach-Object {[Convert]::ToByte($_,16)})
    if($b.Length -ne $Size){throw "Unexpected byte count at $at"}
    return ,$b
}
# Verify the common dispatch wrapper and nested handoff.
foreach($pair in @(@{site='+0xb5c4470';target=0xb5accf0},@{site='+0xb5b65e6';target=0xfae7210})){
    $line=(Invoke-NativeJson "({code:phoenix.native.dis('$($pair.site)',1)})").code[0]
    $m=[regex]::Match($line,'\bcall\s+([0-9a-f]{8,16})h\b','IgnoreCase')
    if(-not $m.Success -or ((Get-Address $m.Groups[1].Value)-$base) -ne $pair.target){throw "Unexpected dispatch call: $line"}
}
$budget=30000
while($queue.Count -gt 0 -and $functions.Count -lt 9 -and $budget -gt 0){
    $job=$queue.Dequeue()
    try{
        $f=Get-Function $job.at ([Math]::Min($(if($job.depth -eq 0){22000}else{1600}),$budget))
        if(-not $seen.Add([string]$f.at)){continue}
        $budget-=$f.code.Count
        $f.depth=$job.depth
        $f.refs=$null
        try{$f.refs=(Invoke-NativeJson "({refs:phoenix.native.refs('$($f.at)')})").refs}
        catch{$issues.Add(@{stage='refs';at=$f.at;error=$_.Exception.Message})}
        $f.scalar=@($f.code -match '\b(?:minss|maxss|mulss|divss|ucomiss|comiss|movss|movd|cvtss2sd|cvtsd2ss|vminss|vmaxss|vmulss|vdivss|vmovss)\b')
        $f.callWindows=@(foreach($site in $job.sites){
            if(-not ($f.code -match ('^'+[regex]::Escape($site)+'\s'))){
                try{@{site=$site;code=(Invoke-NativeJson "({code:phoenix.native.dis('$site',80)})").code}}
                catch{$issues.Add(@{stage='call window';at=$site;error=$_.Exception.Message})}
            }
        })
        $tables=[System.Collections.Generic.List[object]]::new()
        $lookup=@{}
        for($i=0;$i -lt $f.code.Count;$i++){$lookup[(Get-LineAddress $f.code[$i])]=$i}
        for($i=0;$i -lt $f.code.Count -and $tables.Count -lt 32;$i++){
            $l=$f.code[$i]
            $m=[regex]::Match($l,'\blea\s+([a-z0-9]+),\[([0-9a-f]{8,16})h\]','IgnoreCase')
            if(-not $m.Success){continue}
            $reg=$m.Groups[1].Value
            $context=@($f.code[[Math]::Max(0,$i-8)..([Math]::Min($i+7,$f.code.Count-1))])
            if(-not ($context -match ('\bmovsxd\s+[a-z0-9]+,\['+[regex]::Escape($reg)+'\+[a-z0-9]+\*4\]'))){continue}
            $table=(Get-Address $m.Groups[2].Value)-$base
            if($table -lt 0 -or $table -ge 0x20000000){continue}
            try{
                $bytes=Read-Bytes $table 256
                $entries=@(for($j=0;$j -lt 64;$j++){
                    $dst=$table+[BitConverter]::ToInt32($bytes,4*$j)
                    if($lookup.ContainsKey([long]$dst)){
                        $n=$lookup[[long]$dst]
                        @{index=$j;target=(Get-Rva $dst);code=@($f.code[$n..([Math]::Min($n+39,$f.code.Count-1))])}
                    }else{@{index=$j;target=$null}}
                })
                $tables.Add(@{at=(Get-Rva $table);context=$context;entries=$entries})
            }catch{$issues.Add(@{stage='table';at=(Get-Rva $table);error=$_.Exception.Message})}
        }
        $f.tables=$tables.ToArray()
        # The naming leaf normalizes 0x0b to index 7; the execution
        # dispatcher may use a different mapping. Treat 7 and 11 only
        # as hypotheses, preserve table context, never mutate anything.
        $paths=[System.Collections.Generic.List[object]]::new()
        $nextCalls=[System.Collections.Generic.List[object]]::new()
        if($job.depth -eq 0){
            foreach($t in $f.tables){
                foreach($entry in @($t.entries | Where-Object {$_.target -and $_.index -in 7,11})){
                    $start=Get-Address $entry.target
                    $pending=[System.Collections.Generic.Queue[long]]::new()
                    $visited=[System.Collections.Generic.HashSet[long]]::new()
                    $lines=[System.Collections.Generic.List[string]]::new()
                    $pathCalls=[System.Collections.Generic.List[object]]::new()
                    $pending.Enqueue($start)
                    while($pending.Count -and $visited.Count -lt 120){
                        $pos=$pending.Dequeue()
                        if(-not $lookup.ContainsKey($pos) -or -not $visited.Add($pos)){continue}
                        $i=$lookup[$pos]
                        $l=$f.code[$i]
                        $lines.Add($l)
                        $m=[regex]::Match($l,'^\+0x[0-9a-f]+\s+(call|j[a-z]+)\s+(?:short\s+)?([0-9a-f]{8,16})h\b','IgnoreCase')
                        $isJump=$l -match '^\+0x[0-9a-f]+\s+jmp\b'
                        $isExit=$l -match '^\+0x[0-9a-f]+\s+(?:ret|ud2|int3)\b'
                        if($m.Success){
                            $dst=(Get-Address $m.Groups[2].Value)-$base
                            if($m.Groups[1].Value -eq 'call'){
                                $window=@($f.code[[Math]::Max(0,$i-8)..$i])
                                $float=[bool]($window -match '\b(?:movss|movd\s+xmm|mulss|divss|minss|maxss|cvtss2sd|cvtsd2ss|vmovss)\b')
                                $rec=@{site=(Get-Rva $pos);target=(Get-Rva $dst);floatNearby=$float;context=$window}
                                $pathCalls.Add($rec)
                                if($float -and $dst -ge 0 -and $dst -lt 0x20000000){$nextCalls.Add($rec)}
                            }elseif($lookup.ContainsKey([long]$dst)){
                                $pending.Enqueue([long]$dst)
                            }
                        }
                        if(-not $isJump -and -not $isExit -and $i+1 -lt $f.code.Count){
                            $pending.Enqueue((Get-LineAddress $f.code[$i+1]))
                        }
                    }
                    $paths.Add(@{table=$t.at;index=$entry.index;target=$entry.target;code=$lines.ToArray();calls=$pathCalls.ToArray();truncated=($pending.Count -gt 0)})
                }
            }
            foreach($c in @($nextCalls | Select-Object -First 40)){
                if($scheduled.Count -ge 9){break}
                if($scheduled.Add([string]$c.target)){
                    $queue.Enqueue(@{at=$c.target;depth=1;sites=@()})
                }
            }
        }
        $f.candidatePaths=$paths.ToArray()
        $constants=[System.Collections.Generic.List[object]]::new()
        $cache=@{}
        foreach($line in $f.scalar){
            $m=[regex]::Match($line,'\[([0-9a-f]{8,16})h\]','IgnoreCase')
            if(-not $m.Success){continue}
            $dst=(Get-Address $m.Groups[1].Value)-$base
            if($dst -lt 0 -or $dst -ge 0x20000000){continue}
            $at=Get-Rva $dst
            if(-not $cache.ContainsKey($at)){
                try{
                    $raw=Read-Bytes $dst 8
                    $v32=[BitConverter]::ToSingle($raw,0)
                    $v64=[BitConverter]::ToDouble($raw,0)
                    $cache[$at]=@{raw=[Convert]::ToHexString($raw);f32=if([float]::IsFinite($v32)){$v32}else{$null};f64=if([double]::IsFinite($v64)){$v64}else{$null}}
                }catch{$cache[$at]=@{error=$_.Exception.Message}}
            }
            $constants.Add(@{instruction=$line;address=$at;value=$cache[$at]})
        }
        $f.constants=$constants.ToArray()
        $functions.Add($f)
        if($f.refs){
            foreach($r in @($f.refs.code)){
                $edges.Add(@{callee=$f.at;site=$r.at;parent=$r.fn;text=$r.text})
            }
            if($job.depth -lt 0){
                foreach($group in @($f.refs.code | Where-Object fn | Group-Object fn | Select-Object -First 4)){
                    if($scheduled.Add([string]$group.Name)){
                        $queue.Enqueue(@{at=$group.Name;depth=$job.depth+1;sites=@($group.Group | ForEach-Object at)})
                    }
                }
            }
        }
        Write-Host ("  {0} instructions; {1} tables" -f $f.code.Count,$tables.Count)
    }catch{$issues.Add(@{stage='body';at=$job.at;error=$_.Exception.Message});Write-Warning $_.Exception.Message}
    Save-Report
}
Save-Report
Write-Host "Report: $output"
