$ErrorActionPreference = 'Stop'

function Invoke-VolumeTrial([string]$Expression, [hashtable]$Headers) {
   Invoke-RestMethod -Uri 'http://127.0.0.1:4242/eval' -Method Post `
      -Headers $Headers -ContentType 'text/plain' -Body $Expression -TimeoutSec 5
}

$stateRoot = Join-Path $env:LOCALAPPDATA 'DiscordPhoenix'
$tokenFiles = 'sunbird', 'sunbird-volume-boost-v5' | ForEach-Object {
   Join-Path $stateRoot "$_\debug-shell-token"
}
$trialHeaders = $null
$statusExpression = "phoenix.native.volumeIntegration('status')"
foreach ($tokenFile in $tokenFiles) {
   if (-not (Test-Path -LiteralPath $tokenFile -PathType Leaf)) { continue }
   $candidate = @{ 'X-Sunbird-Token' = (Get-Content -LiteralPath $tokenFile -Raw).Trim() }
   try {
      $status = Invoke-VolumeTrial $statusExpression $candidate
      $trialHeaders = $candidate
      break
   } catch {
      if ($_.Exception.Response.StatusCode -eq 403) { continue }
      throw 'DevTools не отвечает. Проверьте, что Discord запущен с тестовой DLL и SUNBIRD_DEVTOOLS=1.'
   }
}
if (-not $trialHeaders) {
   throw 'Не найден действующий токен DevTools. Запустите Discord с тестовой DLL и SUNBIRD_DEVTOOLS=1.'
}
if ($status -ne 'ready; no trial' -and $status -notmatch '^stock_proofs=') {
   throw "Эксперимент недоступен. Ответ DevTools: $status"
}
if ($status -match 'restore_required=true') {
   Invoke-VolumeTrial "phoenix.native.volumeIntegration('stop')" $trialHeaders | Out-Host
   $null = Read-Host 'Переоткройте меню предыдущего участника, верните обычную громкость и нажмите Enter'
   $status = Invoke-VolumeTrial $statusExpression $trialHeaders
   if ($status -match 'restore_required=true') { throw 'Прежняя громкость ещё не восстановлена.' }
}

Write-Host 'Проверка начинается до входа в голосовой звонок. Если вы уже в звонке, выйдите сейчас.'
Write-Host 'Скопируйте ID участника из профиля или списка участников, не открывая меню громкости.'
do {
   $participant = (Read-Host 'Вставьте ID участника').Trim()
   $participantId = [uint64]0
} until ($participant -cmatch '^[0-9]{1,20}$' -and
   [uint64]::TryParse($participant, [ref]$participantId) -and $participantId -gt 0)
$null = Read-Host 'Нажмите Enter, пока вы ещё вне звонка'

$start = Invoke-VolumeTrial "phoenix.native.volumeIntegration('start', '$participantId')" $trialHeaders
if ($start -ne 'stock-only validation started') { throw "Не удалось начать проверку. $start" }

try {
   $baseline = Invoke-VolumeTrial $statusExpression $trialHeaders
   Write-Host "До входа в звонок — $baseline"
   Write-Host '1. Войдите в голосовой звонок. Нажмите правой кнопкой на аватар участника прямо в звонке.'
   $null = Read-Host 'Запомните исходную громкость, выставьте 50%, затем 150% и нажмите Enter'
   $status = Invoke-VolumeTrial $statusExpression $trialHeaders
   Write-Host "Штатная громкость — $status"
   Invoke-VolumeTrial "phoenix.native.volumeIntegration('trace')" $trialHeaders | Out-Host
   if ($status -notmatch 'range_installed=true') {
      Write-Warning 'Загруженная DLL не установила расширенный диапазон. Проверка 400% остановлена.'
      return
   }
   $enable = Invoke-VolumeTrial "phoenix.native.volumeIntegration('enable')" $trialHeaders
   if ($enable -ne 'extended gain trial enabled') {
      Write-Warning 'Для включения нужны два подтверждённых изменения штатного ползунка.'
      return
   }

   Write-Host 'Усиление активно две минуты. Если шкала заканчивается на 200%, введите нет.'
   $range = Read-Host '2. Вы видите на ползунке диапазон до 400%? Нажмите Enter, чтобы продолжить, или введите нет'
   if ($range -eq 'нет') { return }
   $null = Read-Host 'Послушайте 200%, вернитесь к 150%, выставьте 400% и нажмите Enter'
   $status = Invoke-VolumeTrial $statusExpression $trialHeaders
   Write-Host "400% — $status"
   Invoke-VolumeTrial "phoenix.native.volumeIntegration('trace')" $trialHeaders | Out-Host
   $heard = Read-Host 'Стало слышимо громче, чем на 200%? Введите да, нет или неясно'

   $null = Read-Host '3. Выставьте 150%, затем 250% и нажмите Enter'
   $at250 = Invoke-VolumeTrial $statusExpression $trialHeaders
   $null = Read-Host 'Передвиньте сразу с 250% на 400% и нажмите Enter'
   $at400 = Invoke-VolumeTrial $statusExpression $trialHeaders
   Write-Host "250% — $at250"
   Write-Host "250% → 400% — $at400"
   Write-Host "Слышимое усиление — $heard"
} finally {
   $stopped = Invoke-VolumeTrial "phoenix.native.volumeIntegration('stop')" $trialHeaders
   if ($stopped -match 'restore_required=true') {
      $null = Read-Host 'Переоткройте меню, верните исходную громкость (если она была 0%, сначала выставьте ненулевую) и нажмите Enter'
      $status = Invoke-VolumeTrial $statusExpression $trialHeaders
      Write-Host "После восстановления — $status"
      if ($status -match 'restore_required=true') {
         Write-Warning 'Громкость ещё не восстановлена. В штатном меню выберите другое ненулевое значение, затем верните исходное.'
      }
   } else {
      Write-Host 'Проверка остановлена. Верните исходное положение штатного ползунка.'
   }
}
