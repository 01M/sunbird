# VolumeBooster reapply producer census: build 2383, count-only, stock gain.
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
if (-not $process.Count) { throw 'Start the stock-only lifecycle client first.' }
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

# Reject active builds, even if they expose the older shadow API.
$ready=(Invoke-NativeJson '({ready:phoenix.native.volumeScopeLifecycleRevision===1 && typeof phoenix.native.volumeScopeLifecycleReady==="function" && phoenix.native.volumeScopeLifecycleReady() && typeof phoenix.native.volumeScopeActiveRevision==="undefined"})').ready
if(-not $ready){throw 'Lifecycle hooks not ready or active build detected. Do not continue.'}
# Exact earlier observed or statically established direct call edges.
# Zero log budget: observe::record increments total_hits before returning,
# and therefore never captures register or heap previews in these hooks.
$sites=@(
    # 0x719426b is a captured return address, not a validated direct call.
    # Instead verify the known outgoing conversion call within this body.
    @{name='slider';at='+0xdb33cb0';call='+0xdb33d8a';target='+0x4ae3c07';inside=$true},
    @{name='map';at='+0x6067f70';call='+0x59cc23e'},
    @{name='receiver';at='+0x8b15f3f';call='+0xf04dc77'},
    @{name='task';at='+0x8b2bb90';call='+0x8b16024'}
)
function Get-Address([string]$Value){
    if($Value -notmatch '^(?:\+?0x)?[0-9a-f]+h?$'){throw "Invalid hex address: $Value"}
    [Convert]::ToInt64(($Value -replace '^\+?0x','' -replace 'h$',''),16)
}
$base=Get-Address (Invoke-NativeJson '({base:phoenix.native.base})').base
$checks=[System.Collections.Generic.List[object]]::new()
foreach($site in $sites){
    $line=(Invoke-NativeJson "({code:phoenix.native.dis('$($site.call)',1)})").code[0]
    $m=[regex]::Match($line,'\bcall\s+([0-9a-f]{8,16})h\b','IgnoreCase')
    $bounds=(Invoke-NativeJson "({bounds:phoenix.native.fn('$($site.at)')||null})").bounds
    $target=if($site.target){$site.target}else{$site.at}
    $callOk=$m.Success -and ((Get-Address $m.Groups[1].Value)-$base) -eq (Get-Address $target)
    $boundsOk=$null -ne $bounds -and $bounds.Count -eq 2 -and (Get-Address $bounds[0]) -eq (Get-Address $site.at) -and (Get-Address $bounds[1]) -gt (Get-Address $site.at)
    if($site.inside -and $boundsOk){
        $boundsOk=(Get-Address $site.call) -ge (Get-Address $bounds[0]) -and ((Get-Address $site.call)+5) -le (Get-Address $bounds[1])
    }
    $ok=$callOk -and $boundsOk
    $checks.Add(@{name=$site.name;call=$site.call;at=$site.at;target=$target;matches=$ok;callOk=$callOk;boundsOk=$boundsOk;bounds=$bounds;instruction=$line})
    Write-Host "Preflight $($site.name): call=$callOk bounds=$boundsOk | $line | bounds=$($bounds -join ' .. ')"
}
if(@($checks | Where-Object {-not $_.matches}).Count){
    throw 'Preflight failed. Send all Preflight lines. No hooks installed.'
}
$idA=Read-Host 'Discord User ID A (строка)'
$idB=Read-Host 'Discord User ID B (строка)'
if($idA -notmatch '^[1-9][0-9]{0,19}$' -or $idB -notmatch '^[1-9][0-9]{0,19}$' -or $idA -ceq $idB){throw 'Invalid IDs'}
$a=ConvertTo-Json -InputObject $idA -Compress
$b=ConvertTo-Json -InputObject $idB -Compress
function Get-Hooks {
    (Invoke-NativeJson '({hooks:phoenix.native.hooks()})').hooks
}
if(@(Get-Hooks | Where-Object {$_.at -in $sites.at}).Count){throw 'Existing target observer found; no hooks installed.'}
$ids=@{}
$results=[System.Collections.Generic.List[object]]::new()
$cleanup=[System.Collections.Generic.List[object]]::new()
$issues=[System.Collections.Generic.List[object]]::new()
$runId=[guid]::NewGuid().ToString('N').Substring(0,8)
$output=Join-Path (Get-Location) "volume-reapply-producer-v1-$runId.json"
function Save-Report {
    [ordered]@{
        build=2383;captureRevision=2;mode='stock-only-counts';checks=$checks.ToArray()
        phases=$results.ToArray();cleanup=$cleanup.ToArray();issues=$issues.ToArray()
        limitations='Function entry totals are unfiltered across users and threads; not causal or per-target. Reentrant callbacks may be skipped. Scope report is separately keyed to A/B. Physical click is an operator action, not independently verified. No register or heap previews requested; no native gain changes.'
    } | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
function Get-Counts {
    $hooks=@(Get-Hooks)
    $out=[ordered]@{}
    foreach($site in $sites){
        $matches=@($hooks | Where-Object {$_.at -eq $site.at -and $_.id -eq $ids[$site.name]})
        if($matches.Count -ne 1 -or $null -eq $matches[0].total_hits -or $matches[0].hits -ne 0){
            throw "Count-only observer missing or unexpected logging for $($site.name)"
        }
        $out[$site.name]=[long]$matches[0].total_hits
    }
    return $out
}
Write-Host "Report: $output"
Write-Host 'Перед началом: в звонке, A не заглушён, громкость A ровно 200%. B не трогай. Слушать никого не нужно.'
[void](Read-Host 'Enter, когда готов')
$armed=$false
try {
    foreach($site in $sites){
        $id=(Invoke-NativeJson "({id:phoenix.native.hook('$($site.at)',0)})").id
        if($null -eq $id){throw "Missing observer ID for $($site.name)"}
        $ids[$site.name]=$id
    }
    foreach($job in @(
        @{name='Idle';action='Ничего не делай, автоматическая запись.'},
        @{name='Same200';action='Один клик по крайней правой точке ползунка A, оставь 200%.'},
        @{name='Set50';action='Установи A на 50%.'},
        @{name='Restore200';action='Установи A обратно на 200%.'}
    )){
        Write-Host "$($job.name) — $($job.action)"
        [void](Read-Host 'Enter для начала записи (действие пока не выполняй)')
        $before=Get-Counts
        $armed=(Invoke-NativeJson "({ok:phoenix.native.volumeScopeStart($a,$b)})").ok
        if(-not $armed){throw 'Scope not started'}
        if($job.name -eq 'Idle'){
            Start-Sleep -Seconds 5
        }else{
            Write-Host "ЗАПИСЬ ИДЁТ: $($job.action)"
            [void](Read-Host 'Выполни одно действие, затем Enter здесь')
            Start-Sleep -Seconds 3
        }
        $r=Invoke-NativeJson 'JSON.parse(phoenix.native.volumeScopeFinish())'
        $armed=$false
        $after=Get-Counts
        $delta=[ordered]@{}
        foreach($site in $sites){
            $key=$site.name
            $delta[$key]=$after[$key]-$before[$key]
            if($delta[$key] -lt 0){throw "Counter reset: $key"}
        }
        $results.Add(@{phase=$job.name;before=$before;after=$after;delta=$delta;report=$r;operatorCompleted=$true})
        Save-Report
        Write-Host "slider=$($delta.slider); map=$($delta.map); receiver=$($delta.receiver); task=$($delta.task); A matched=$($r.labels[0].matched)"
        if($r.expired -or $r.blocked -or $r.pending_restore -or $r.invalid -ne 0 -or $r.unbound -ne 0 -or $r.replay_unbound -ne 0 -or $r.overlap -ne 0 -or @($r.labels | Where-Object rejected -gt 0).Count){
            throw 'Scope capture not clean; report saved.'
        }
        if($job.name -in 'Set50','Restore200'){
            $t=$r.labels[0]
            $expected=if($job.name -eq 'Set50'){0.14358729}else{1.9952623}
            if($t.matched -eq 0 -or $null -eq $t.last_input -or [Math]::Abs($t.last_input-$expected) -gt 0.00001 -or $t.last_input -ne $t.last_output -or @($sites | Where-Object {$delta[$_.name] -eq 0}).Count){
                Write-Warning 'Положительный контроль не подтверждён полностью; результат останется диагностическим.'
            }
        }
    }
}catch{
    $issues.Add(@{stage='capture';error=$_.Exception.Message})
    throw
}finally{
    if($armed){
        try{[void](Invoke-NativeJson '({ok:phoenix.native.volumeScopeCancel()})')}
        catch{$issues.Add(@{stage='cancel';error=$_.Exception.Message})}
    }
    foreach($site in $sites){
        if(-not $ids.ContainsKey($site.name)){continue}
        try{
            $id=$ids[$site.name]
            $current=@(Get-Hooks | Where-Object {$_.at -eq $site.at -and $_.id -eq $id})
            if($current.Count -ne 1){throw 'Observer ownership no longer matches'}
            $ok=(Invoke-NativeJson "({removed:phoenix.native.unhook($id)})").removed
            $cleanup.Add(@{name=$site.name;removed=$ok})
        }catch{$cleanup.Add(@{name=$site.name;removed=$false;error=$_.Exception.Message})}
    }
    Save-Report
    if($issues.Count -or @($cleanup | Where-Object {-not $_.removed}).Count){Write-Warning 'При ошибках очистки закрой Phoenix перед повтором. Усиление не включалось.'}
    Write-Host "Report: $output"
}
