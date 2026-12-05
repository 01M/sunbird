# VolumeBooster lifecycle census: build 2383 only, stock gain.
[CmdletBinding()]
param(
    [ValidateSet('All','Idle','Set50','Mute','Unmute','Leave','Join','Set200','Same200')]
    [string]$Phase = 'All'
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
$idA=Read-Host 'Discord User ID A (строка)'
$idB=Read-Host 'Discord User ID B (строка)'
if($idA -notmatch '^[1-9][0-9]{0,19}$' -or $idB -notmatch '^[1-9][0-9]{0,19}$' -or $idA -ceq $idB){throw 'Invalid IDs'}
$a=ConvertTo-Json -InputObject $idA -Compress
$b=ConvertTo-Json -InputObject $idB -Compress
$results=[System.Collections.Generic.List[object]]::new()
$runId=[guid]::NewGuid().ToString('N').Substring(0,8)
$output=Join-Path (Get-Location) "volume-scope-lifecycle-v1-$runId.json"
function Save-Report {
    [ordered]@{build=2383;lifecycleRevision=1;mode='stock-only';requestedPhase=$Phase;phases=$results.ToArray();limitations='Operator actions, not independent lifecycle detection. Tag 9 layout and one-to-one binding hypotheses. Zero replay is a valid observation, not a pass. No audio, IDs, addresses or gain substitutions.'} |
        ConvertTo-Json -Depth 20 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
$jobs=@(
    @{name='Idle';action='Ничего не делай. Фоновая запись 5 секунд.'},
    @{name='Set50';action='Установи громкость A на 50% (если уже 50%, сначала измени её на другое значение).'},
    @{name='Mute';action='Локально заглуши A через контекстное меню (Mute), не двигай ползунок.'},
    @{name='Unmute';action='Сними локальное заглушение A (Unmute), не двигай ползунок.'},
    @{name='Leave';action='Выйди из голосового канала.'},
    @{name='Join';action='Зайди обратно в тот же голосовой канал. Дождись подключения.'},
    @{name='Set200';action='Установи громкость A на 200%.'}
)
if($Phase -eq 'Same200'){
    $jobs=@(@{name='Same200';action='Один раз нажми на крайнюю правую точку ползунка громкости A. До начала записи у A уже должно быть 200%; после клика тоже 200%. Не перетаскивай ползунок и не используй mute.'})
}elseif($Phase -ne 'All'){$jobs=@($jobs | Where-Object name -eq $Phase)}
Write-Host "Report: $output"
Write-Host 'Усиления нет. Слушать участников не нужно. Для All начни в звонке с A/B, A не заглушён локально. В конце громкость A будет 200%.'
if($Phase -eq 'Same200'){
    Write-Host 'До начала записи: находись в звонке, A не заглушён локально, установи ему 200% и подожди несколько секунд.'
    Write-Host 'Проверяем только повторную установку того же значения. Ноль событий — допустимый результат.'
}
$armed=$false
try {
    foreach($job in $jobs){
        Write-Host ""
        Write-Host "$($job.name) — $($job.action)"
        [void](Read-Host 'Enter для начала записи (действие пока не выполняй)')
        $armed=(Invoke-NativeJson "({ok:phoenix.native.volumeScopeStart($a,$b)})").ok
        if(-not $armed){throw 'Scope not started'}
        if($job.name -eq 'Idle'){
            Start-Sleep -Seconds 5
        }else{
            Write-Host "ЗАПИСЬ ИДЁТ: $($job.action)"
            [void](Read-Host 'После этого одного действия вернись сюда и нажми Enter')
            Start-Sleep -Seconds 3
        }
        $r=Invoke-NativeJson 'JSON.parse(phoenix.native.volumeScopeFinish())'
        $armed=$false
        $results.Add(@{phase=$job.name;report=$r;operatorCompleted=$true})
        Save-Report
        $updates=($r.labels | Measure-Object -Property matched -Sum).Sum
        $replays=($r.replay_labels | Measure-Object -Property matched -Sum).Sum
        Write-Host "Update matched=$updates; replay calls=$($r.replay); replay matched=$replays; replay unbound=$($r.replay_unbound); tag9=$($r.tags[9]); tag11=$($r.tags[11])"
        if($job.name -eq 'Same200'){
            $t=$r.labels[0]
            Write-Host "A: dispatch=$($t.dispatch); matched=$($t.matched); max_stock=$($t.max_stock); low_stock=$($t.low_stock); zero_stock=$($t.zero_stock); last=$($t.last_input) -> $($t.last_output)"
            Write-Host 'Результат диагностический; отсутствие событий не означает ошибку. Не повторяй клик.'
        }
        if($r.expired -or $r.blocked -or $r.pending_restore){throw 'Capture incomplete or unexpected active state; report saved.'}
        if($r.invalid -ne 0 -or $r.unbound -ne 0 -or $r.replay_unbound -ne 0 -or @($r.replay_labels | Where-Object rejected -gt 0).Count){
            Write-Warning 'Наблюдались несовпадения или неподтверждённые цепочки. Сохранены для анализа; gain не изменён.'
        }
    }
}finally{
    if($armed){
        try{[void](Invoke-NativeJson '({ok:phoenix.native.volumeScopeCancel()})')}
        catch{Write-Warning 'Capture cancel failed; close client before another run.'}
    }
    Write-Host "Report: $output"
}
