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
if (-not $process.Count) { throw 'Start the existing v11 test client first.' }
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
# Inspect the live v11 cap operand and the next participant method.
# Confirm the method is still the one resolved by the dynamic capture.
$slot=(Invoke-NativeJson '({ptr:phoenix.native.readU64("+0x16cbce80")})').ptr
if(-not $slot -or (Get-Address $slot)-$base -ne 0xe2c7470){throw 'Concrete method slot differs'}
$capCode=(Invoke-NativeJson '({code:phoenix.native.dis("+0xfae9867",13)})').code
$matchCap=[regex]::Match($capCode[0],'\bmovss\s+xmm6,\[([0-9a-f]{8,16})h\]','IgnoreCase')
if(-not $matchCap.Success){throw "Unexpected live cap instruction: $($capCode[0])"}
$literal=(Get-Address $matchCap.Groups[1].Value)-$base
if($literal -lt 0 -or $literal -ge 0x20000000){throw 'Cap operand outside expected image range'}
$literalRva=Get-Rva $literal
$raw=(Invoke-NativeJson "({raw:phoenix.native.read('$literalRva',4)})").raw
$bytes=[byte[]]($raw.Trim() -split '\s+' | ForEach-Object {[Convert]::ToByte($_,16)})
if($bytes.Length -ne 4){throw 'Unexpected cap literal length'}
$capValue=[BitConverter]::ToSingle($bytes,0)
$callLine=(Invoke-NativeJson '({code:phoenix.native.dis("+0xfae98a3",1)})').code[0]
$m=[regex]::Match($callLine,'\bcall\s+([0-9a-f]{8,16})h\b','IgnoreCase')
if(-not $m.Success -or ((Get-Address $m.Groups[1].Value)-$base) -ne 0xfc827b0){throw "Unexpected participant handoff: $callLine"}
$liveCap=@{code=$capCode;literal=$literalRva;raw=$raw;value=if([float]::IsFinite($capValue)){$capValue}else{$null};postCall=$callLine}
Write-Host "Live participant cap: $capValue"
$functions=[System.Collections.Generic.List[object]]::new()
$issues=[System.Collections.Generic.List[object]]::new()
$constantCache=@{}
$queue=[System.Collections.Generic.Queue[object]]::new()
$seen=[System.Collections.Generic.HashSet[string]]::new()
$scheduled=[System.Collections.Generic.HashSet[string]]::new()
foreach($at in @('+0xfc827b0')){
    $queue.Enqueue(@{at=$at;depth=0})
    [void]$scheduled.Add($at)
}
$output=Join-Path (Get-Location) 'volume-audio-path-capture.json'
function Save-Report {
    [ordered]@{
        liveCap=$liveCap;base=$baseText;methodSlot='+0x16cbce80';method='+0xe2c7470'
        functions=$functions.ToArray();pending=$queue.ToArray();issues=$issues.ToArray();anchors=$anchors.ToArray();anchorCandidates=@($rank.Values | Sort-Object score -Descending);anchorBodies=$anchorBodies.ToArray()
        limitations='Static code and named source anchors only. Candidate DSP functions require dataflow and target identity validation. No audio buffers, identities, hooks, gain changes or runtime gain measurements.'
    } | ConvertTo-Json -Depth 30 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
$anchors=[System.Collections.Generic.List[object]]::new()
$anchorBodies=[System.Collections.Generic.List[object]]::new()
$rank=@{}
# Specific DSP terms, not previously exhausted generic gain setters.
# Case variants are explicit since the native search may be case-sensitive.
foreach($term in @('opus_decode_float','opus_decode','decode_audio','audio_frame','AudioFrame','pcm_samples','pcm_buffer','audio_buffer','AudioBuffer','mix_audio','mix_samples','mix_into','mixer.rs','audio_mixer.rs','resampler.rs','resample','limiter.rs','soft_clip','audio_processing','playout.rs','jitter_buffer','audio_sink','render_audio','participant_audio','receive_audio','decoder.rs')){
    Write-Host "DSP anchor: $term"
    try {
        $hits=@((Invoke-NativeJson "({hits:phoenix.native.strings('$term')})").hits)
        $anchors.Add(@{term=$term;hits=$hits;possiblyTruncated=($hits.Count -ge 16)})
        foreach($hit in $hits){
            foreach($load in @($hit.loads)){
                if(-not $load.fn){continue}
                $key=[string]$load.fn
                if(-not $rank.ContainsKey($key)){$rank[$key]=@{at=$key;terms=@();sites=@();score=0}}
                $c=$rank[$key]
                if($term -notin $c.terms){
                    $c.terms+=@($term)
                    $c.score+=if($term -match 'opus_decode|mix_|mixer\.rs|limiter\.rs|soft_clip|pcm_|participant_audio|receive_audio'){3}else{1}
                }
                $c.sites+=@(@{term=$term;at=$load.at;stringAt=$hit.at;text=$load.text})
            }
        }
    }catch{$issues.Add(@{stage='anchor';term=$term;error=$_.Exception.Message})}
    Save-Report
}
# Independent ranked candidates. Keep the known setter traversal separate
# so broad string hits cannot use up its decode budget.
$budget=10000
while($queue.Count -gt 0 -and $functions.Count -lt 12 -and $budget -gt 0){
    $job=$queue.Dequeue()
    try{
        $cap=[Math]::Min($budget,$(if($job.depth -eq 0){3500}else{1200}))
        $f=Get-Function $job.at $cap
        if(-not $seen.Add([string]$f.at)){continue}
        $budget-=$f.code.Count
        $f.depth=$job.depth
        $calls=[System.Collections.Generic.List[object]]::new()
        $constants=[System.Collections.Generic.List[object]]::new()
        $start=Get-Address $f.at
        $end=if($f.bounds){Get-Address $f.bounds[1]}else{$start}
        for($i=0;$i -lt $f.code.Count;$i++){
            $l=$f.code[$i]
            if($l -match '\b(?:movss|movsd|mulss|mulsd|divss|divsd|addss|addsd|subss|subsd|minss|minsd|maxss|maxsd|ucomiss|ucomisd|comiss|comisd|andps|andpd|movaps|movups)\b' -and $l -match '\[([0-9a-f]{8,16})h\]'){
                $dst=(Get-Address $Matches[1])-$base
                if($dst -ge 0 -and $dst -lt 0x20000000){
                    $rva=Get-Rva $dst
                    if(-not $constantCache.ContainsKey($rva)){
                        try{
                            $raw=(Invoke-NativeJson "({raw:phoenix.native.read('$rva',8)})").raw
                            $bytes=[byte[]]($raw.Trim() -split '\s+' | ForEach-Object {[Convert]::ToByte($_,16)})
                            if($bytes.Length -ne 8){throw 'Unexpected constant length'}
                            $f32=[BitConverter]::ToSingle($bytes,0)
                            $f64=[BitConverter]::ToDouble($bytes,0)
                            $constantCache[$rva]=@{raw=$raw;f32=if([float]::IsFinite($f32)){$f32}else{$null};f64=if([double]::IsFinite($f64)){$f64}else{$null}}
                        }catch{$constantCache[$rva]=@{error=$_.Exception.Message}}
                    }
                    $constants.Add(@{site=($l -split '\s+',2)[0];at=$rva;candidate=$constantCache[$rva]})
                }
            }
            $m=[regex]::Match($l,'^\+0x[0-9a-f]+\s+(call|jmp)\s+(?:short\s+)?([0-9a-f]{8,16})h\b','IgnoreCase')
            if(-not $m.Success){continue}
            $dst=(Get-Address $m.Groups[2].Value)-$base
            if($dst -lt 0 -or $dst -ge 0x20000000){continue}
            if($m.Groups[1].Value -eq 'jmp' -and $dst -ge $start -and $dst -lt $end){continue}
            $context=@($f.code[[Math]::Max(0,$i-10)..$i])
            $float=[bool]($context -match '\b(?:movss|movsd|movaps\s+xmm[0-3],xmm[0-9]|movd\s+xmm|mulss|divss|minss|maxss|cvtss2sd)\b')
            $calls.Add(@{site=($l -split '\s+',2)[0];target=(Get-Rva $dst);floatNearby=$float;context=$context;kind=$m.Groups[1].Value})
        }
        $f.calls=$calls.ToArray()
        $f.constants=$constants.ToArray()
        if($job.depth -eq 0){
            try{$f.refs=(Invoke-NativeJson "({refs:phoenix.native.refs('$($f.at)')})").refs}
            catch{$issues.Add(@{at=$f.at;stage='refs';error=$_.Exception.Message})}
        }
        $functions.Add($f)
        if($job.depth -lt 3){
            $added=0
            foreach($call in @($calls | Where-Object {$job.depth -eq 0 -or $_.floatNearby -or $_.kind -eq 'jmp'} | Sort-Object -Property @{Expression={$_.floatNearby};Descending=$true})){
                if($scheduled.Add([string]$call.target)){
                    $queue.Enqueue(@{at=$call.target;depth=$job.depth+1})
                    $added++
                    if($added -ge 5){break}
                }
            }
        }
        Write-Host ("  {0} instructions; {1} direct edges" -f $f.code.Count,$calls.Count)
    } catch {
        $issues.Add(@{at=$job.at;error=$_.Exception.Message})
        Write-Warning $_.Exception.Message
    }
    Save-Report
}
# Decode a limited number of independent candidates. Rank by distinct
# terms and prioritize specific names; a string xref is not a DSP function.
$anchorBudget=6000
foreach($candidate in @($rank.Values | Sort-Object -Property @{Expression={$_.score};Descending=$true},at | Select-Object -First 12)){
    if($anchorBudget -le 0){break}
    if($seen.Contains([string]$candidate.at)){continue}
    try {
        $f=Get-Function $candidate.at ([Math]::Min(600,$anchorBudget))
        $anchorBudget-=$f.code.Count
        $f.anchor=$candidate
        $f.dspCandidates=@($f.code -match '\b(?:v?mulps|v?mulss|v?addps|v?addss|v?minps|v?maxps|v?minss|v?maxss|vfmadd[0-9]+ps|v?cvtdq2ps|v?cvtps2dq|v?packssdw|v?movups)\b')
        # Preserve references near the actual load when a large function
        # was truncated, rather than assuming the first 600 lines suffice.
        $windows=[System.Collections.Generic.List[object]]::new()
        foreach($site in @($candidate.sites | Select-Object -ExpandProperty at -Unique | Select-Object -First 3)){
            if(-not ($f.code -match ('^'+[regex]::Escape($site)+'\s'))){
                try{$windows.Add(@{at=$site;code=(Invoke-NativeJson "({code:phoenix.native.dis('$site',50)})").code})}
                catch{$issues.Add(@{stage='anchor window';at=$site;error=$_.Exception.Message})}
            }
        }
        $f.anchorWindows=$windows.ToArray()
        $anchorBodies.Add($f)
    }catch{$issues.Add(@{stage='anchor body';at=$candidate.at;error=$_.Exception.Message})}
    Save-Report
}
Save-Report
Write-Host "Report: $output"
