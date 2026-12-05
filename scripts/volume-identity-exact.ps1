# VolumeBooster research: build 2383 only. Temporary observation hooks only; no gain substitutions.
[CmdletBinding()]
param(
    [ValidateSet('A1','B1','A2','B2','A3','B3')]
    [string]$StartPhase = 'A1'
)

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


$state=Invoke-Native 'phoenix.native.volumeBoostProbe("status")'
if($state -notmatch 'mode: stock;' -or $state -match 'unavailable'){throw 'Включи штатный режим через volumeBoostProbe("cancel").'}
$ready=(Invoke-NativeJson '({ready:typeof phoenix.native.volumeIdentityHook==="function" && phoenix.native.volumeIdentityRevision===3 && typeof phoenix.native.volumeIdentityExpect==="function"})').ready
if(-not $ready){throw 'Нужна новая минимальная DLL с SUNBIRD_VOLUME_IDENTITY_TRACE=1.'}
$targets=@(
    @{at='+0x6067f70';stage='map'},
    @{at='+0x86b2a10';stage='constructor'},
    @{at='+0xfbfb830';stage='lookup'},
    @{at='+0xfae7210';stage='dispatch'}
)
$sites=@($targets | ForEach-Object at)
foreach($pair in @(@{site='+0x59cc23e';target=0x6067f70},@{site='+0xb5b65e6';target=0xfae7210},@{site='+0xfae988e';target=0xfbfb830})){
    $line=(Invoke-NativeJson "({code:phoenix.native.dis('$($pair.site)',1)})").code[0]
    $m=[regex]::Match($line,'\bcall\s+([0-9a-f]{8,16})h\b','IgnoreCase')
    if(-not $m.Success -or ((Get-Address $m.Groups[1].Value)-$base) -ne $pair.target){throw "Unexpected call at $($pair.site)"}
}
$tail=(Invoke-NativeJson '({code:phoenix.native.dis("+0xe2c74a0",1)})').code[0]
$m=[regex]::Match($tail,'\bjmp\s+([0-9a-f]{8,16})h\b','IgnoreCase')
if(-not $m.Success -or ((Get-Address $m.Groups[1].Value)-$base) -ne 0x86b2a10){throw 'Unexpected constructor tail call.'}
function Get-Hooks { (Invoke-NativeJson '({hooks:phoenix.native.hooks()})').hooks }
function Get-Snapshot { foreach($e in (Invoke-RestMethod -Uri "$endpoint/events?limit=256" -Headers $headers -TimeoutSec 5)){ $e } }
$phases=@(
    @{name='A1';instruction='Первый человек (A)'},
    @{name='B1';instruction='Другой человек (B)'},
    @{name='A2';instruction='Снова первый (A)'},
    @{name='B2';instruction='Снова второй (B)'},
    @{name='A3';instruction='После переподключения: первый (A)'},
    @{name='B3';instruction='После переподключения: второй (B)'}
)
$results=[System.Collections.Generic.List[object]]::new()
# A continuation is a separate report, never a silent merge with an old
# capture. Compare aliases offline only when the process has not restarted.
$runId=[guid]::NewGuid().ToString('N').Substring(0,8)
$output=Join-Path (Get-Location) "volume-identity-exact-v3-from-$StartPhase-$runId.json"
Write-Host "Report: $output"
function Save-Report {
    [ordered]@{
        build=2383;revision=3;validatorRevision=3;mode='stock';startPhase=$StartPhase;phases=$results.ToArray()
        limitations='Exact local u64 comparison for map and canonical decimal string keys; only A/B/other/null labels exported. Other aliases remain process-local hashes and may collide. Reconnect is operator-performed, not independently detected. Consecutive non-overlapping triples in each thread, with interleaved other-thread events allowed, are correlation, not causal proof. No gain changes.'
    } | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
$idA = Read-Host 'Discord User ID A (строка)'
$idB = Read-Host 'Discord User ID B (строка)'
if($idA -notmatch '^[1-9][0-9]{0,19}$' -or $idB -notmatch '^[1-9][0-9]{0,19}$' -or $idA -ceq $idB){
    throw 'IDs must be distinct canonical decimal strings.'
}
$idAJson = ConvertTo-Json -InputObject $idA -Compress
$idBJson = ConvertTo-Json -InputObject $idB -Compress
Write-Host 'Оба участника в одном звонке. Один-два коротких изменения ползунка на фазу, не перетаскивай долго. Все фазы в штатном режиме.'
$started=$false
foreach($phase in $phases){
    if($phase.name -eq $StartPhase){$started=$true}
    if(-not $started){continue}
    if($phase.name -eq 'A3'){
        [void](Read-Host 'Выйди из голосового канала и зайди снова к тем же A/B. Нажми Enter после подключения')
    }
    $attempt=0
    do {
    $attempt++
    Write-Host ""
    Write-Host "$($phase.name): $($phase.instruction) (попытка $attempt)"
    [void](Read-Host 'Enter для начала записи')
    $state=Invoke-Native 'phoenix.native.volumeBoostProbe("status")'
    if($state -notmatch 'mode: stock;' -or $state -match 'unavailable'){throw 'Stock mode required for each attempt.'}
    if(@(Get-Hooks | Where-Object at -in $sites).Count){throw 'Existing target observer found.'}
    $before=@(Get-Snapshot | Where-Object source -eq 'volumeIdentity' | ForEach-Object {[long]$_.seq})
    $floor=if($before.Count){($before | Measure-Object -Maximum).Maximum}else{0}
    $ids=@{}
    $events=[System.Collections.Generic.List[object]]::new()
    $cleanup=[System.Collections.Generic.List[object]]::new()
    $counts=@()
    $errorStage=$null
    $expectationCleared=$false
    try {
        $ready=(Invoke-NativeJson "({ok:phoenix.native.volumeIdentityExpect($idAJson,$idBJson)})").ok
        if(-not $ready){throw "Identity expectation rejected."}
        foreach($t in $targets){
            $ids[$t.at]=(Invoke-NativeJson "({id:phoenix.native.volumeIdentityHook('$($t.at)',32,'$($t.stage)')})").id
        }
        Write-Host "ЗАПИСЬ ИДЁТ: $($phase.instruction). Перейди в Discord, немного измени его громкость."
        [void](Read-Host 'Вернись сюда и нажми Enter после изменения')
        foreach($e in (Get-Snapshot)){
            if($e.source -ne 'volumeIdentity' -or [long]$e.seq -le $floor){continue}
            if($e.stage -in @('gain-update','gain-replay')){
                if($e.hook -ne $ids['+0xfae7210']){continue}
            } elseif($e.at -notin $sites -or $e.hook -ne $ids[$e.at]){continue}
            # Whitelist the sanitized fields even though this event type
            # never exports raw arguments or key bytes.
            $key=if($e.key){@{length=$e.key.length;decimal=$e.key.decimal;bytes_alias=$e.key.bytes_alias;number_alias=$e.key.number_alias}}else{$null}
            $events.Add(@{seq=$e.seq;stage=$e.stage;at=$e.at;caller=$e.caller;map_key=$e.map_key;key=$key;value=$e.value;thread_alias=$e.thread_alias;connection_alias=$e.connection_alias;handle_alias=$e.handle_alias;object_alias=$e.object_alias;expected_match=$e.expected_match})
        }
        $counts=@(Get-Hooks | Where-Object at -in $sites | ForEach-Object {@{at=$_.at;hits=$_.hits;totalHits=$_.total_hits;leafHits=$_.leaf_hits;possiblyCapped=($_.hits -ge 32 -or $_.leaf_hits -ge 32)}})
    } catch {
        $errorStage='capture failed'
        Write-Warning 'Capture failed; cleanup will run.'
    } finally {
        foreach($at in $ids.Keys){
            try{$ok=(Invoke-NativeJson "({removed:phoenix.native.unhook($($ids[$at]))})").removed;$cleanup.Add(@{at=$at;removed=$ok})}
            catch{$cleanup.Add(@{at=$at;removed=$false})}
        }
        try{$expectationCleared=(Invoke-NativeJson '({ok:phoenix.native.volumeIdentityExpect("","")})').ok}
        catch{$expectationCleared=$false}
    }
    $ordered=@($events.ToArray() | Sort-Object seq)
    $expectedLabel=$phase.name.Substring(0,1)
    $identity=@($ordered | Where-Object stage -in @('map-default','constructor','participant-dispatch'))
    $wrong=@($identity | Where-Object expected_match -cne $expectedLabel)
    $dispatch=@($ordered | Where-Object stage -eq 'participant-dispatch')
    $lookup=@($ordered | Where-Object stage -eq 'audio-lookup')
    $leaf=@($ordered | Where-Object stage -eq 'gain-update')
    # Global sequence numbers can interleave unrelated worker threads.
    # Require complete, non-overlapping triples in each thread's own event
    # order; do not skip unexpected events on that thread or reuse a leaf.
    $triples=0
    $sequenceUnique=(@($ordered | Group-Object seq | Where-Object Count -ne 1).Count -eq 0)
    $correlationOk=$sequenceUnique
    foreach($group in ($ordered | Group-Object thread_alias)){
        $threadEvents=@($group.Group | Sort-Object seq)
        $i=0
        while($i -lt $threadEvents.Count){
            $e=$threadEvents[$i]
            if($e.stage -in @('map-default','constructor')){
                $i++
                continue
            }
            if($e.stage -ne 'participant-dispatch' -or ($i+2) -ge $threadEvents.Count){
                $correlationOk=$false
                break
            }
            $l=$threadEvents[$i+1]
            $g=$threadEvents[$i+2]
            if(-not ($e.thread_alias -and $l.stage -eq 'audio-lookup' -and
                $g.stage -eq 'gain-update' -and $e.expected_match -ceq $expectedLabel -and
                $e.connection_alias -and $null -ne $e.value -and $null -ne $g.value -and
                $g.value -eq $e.value -and $l.handle_alias -and $g.object_alias)){
                $correlationOk=$false
                break
            }
            $triples++
            $i+=3
        }
    }
    $dispatchCount=$dispatch.Count
    $mapCount=@($identity | Where-Object stage -eq 'map-default').Count
    $ctorCount=@($identity | Where-Object stage -eq 'constructor').Count
    $capped=@($counts | Where-Object possiblyCapped).Count -gt 0
    $otherwisePassed=($dispatchCount -gt 0 -and $mapCount -eq $dispatchCount -and $ctorCount -eq $dispatchCount -and
        $wrong.Count -eq 0 -and $lookup.Count -eq $dispatchCount -and $leaf.Count -eq $dispatchCount -and
        $triples -eq $dispatchCount -and $correlationOk -and $counts.Count -eq 4 -and -not $errorStage -and
        $expectationCleared -and $cleanup.Count -eq 4 -and @($cleanup | Where-Object {-not $_.removed}).Count -eq 0)
    $passed=$otherwisePassed -and -not $capped
    $verification=@{expected=$expectedLabel;identityEvents=$identity.Count;mismatches=$wrong.Count;triples=$triples;correlationOk=$correlationOk;capturedDispatch=$dispatchCount;capped=$capped;passed=$passed}
    $results.Add(@{phase=$phase.name;attempt=$attempt;events=$ordered;counts=$counts;cleanup=$cleanup.ToArray();expectationCleared=$expectationCleared;verification=$verification;error=$errorStage})
    Save-Report
    Write-Host "$($phase.name): $($events.Count) записей"
    foreach($stage in @('map-default','constructor','participant-dispatch','audio-lookup','gain-update')){
        $n=@($events | Where-Object stage -eq $stage).Count
        Write-Host "  $stage : $n"
    }
    if(-not @($events | Where-Object stage -eq 'participant-dispatch').Count){Write-Warning 'Нет событий нужной команды; фаза неполная.'}
    Write-Host "  exact ID: $($identity.Count-$wrong.Count)/$($identity.Count); triples: $triples/$dispatchCount; passed: $passed"
    if($errorStage -or -not $expectationCleared -or $cleanup.Count -ne 4 -or @($cleanup | Where-Object {-not $_.removed}).Count){throw 'Capture or cleanup incomplete; restart client if an observer remains.'}
    if(-not $passed){
        if(-not ($capped -and $otherwisePassed)){
            throw 'Phase not verified. Report saved; do not enable gain modifications.'
        }
        Write-Warning 'Лимит записи достигнут. Попытка сохранена как непройденная.'
        $retry=Read-Host 'Enter — повторить только эту фазу (один клик по ползунку); Q — закончить'
        if($retry -ne ''){throw 'Capture stopped; partial report saved.'}
    }
    } while(-not $passed)
}
Write-Host "Report: $output"
