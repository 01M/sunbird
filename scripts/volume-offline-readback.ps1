param([switch]$ObserveSync)

$ErrorActionPreference = 'Stop'

$discordRoot = Join-Path $env:LOCALAPPDATA 'DiscordPhoenix'
$appDir = Join-Path $discordRoot 'app'
$discordExe = Join-Path $appDir 'Discord.exe'
$probeHome = Join-Path $discordRoot 'sunbird-volume-boost-v5'
$tokenFile = Join-Path $probeHome 'debug-shell-token'
$build = (Resolve-Path (Join-Path $PSScriptRoot '..\target-vb-w03-getter-2498\x86_64-pc-windows-gnu\dev-fast')).Path
$dll = Join-Path $build 'phoenix.dll'
$injector = Join-Path $build 'phoenix-inject.exe'

function Assert-Hash([string]$Path, [string]$Hash) {
   if ((Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash -ne $Hash) {
      throw "Не совпала контрольная сумма $Path."
   }
}

Assert-Hash $dll '90D1F1CC6A35BC94FBE00E2C5D12CE149B235F685B2AF5F236118F53D262CEB4'
Assert-Hash $injector 'AFE1F2084971655A18D05C6B3FB7BEF1EEBCAEEABCE0FC9B5B48F3ACF0DC8329'

function Start-GetterClient {
   if (Get-Process Discord -ErrorAction SilentlyContinue) {
      throw 'Сначала полностью закройте Discord через меню в трее.'
   }
   $stagedDir = Join-Path $env:LOCALAPPDATA 'Sunbird\discord'
   $staged = Get-ChildItem -LiteralPath $stagedDir -Directory -ErrorAction SilentlyContinue |
      Where-Object { $_.Name -eq 'manual' -or $_.Name -match '^\d+(\.\d+)+$' }
   if ($staged) { throw 'Sunbird подготовил обновление Discord. Этот запуск требует сохранения сборки 2498.' }
   Assert-Hash $discordExe '30445D313029BEA0982B106460D96C9033B36E427CA0B6D47D00F7FE87684898'
   $oldHome = $env:PHOENIX_HOME
   $oldDevTools = $env:SUNBIRD_DEVTOOLS
   try {
      $env:PHOENIX_HOME = $probeHome
      $env:SUNBIRD_DEVTOOLS = '1'
      & $injector --discord $appDir $dll
      if ($LASTEXITCODE -ne 0) { throw 'Не удалось запустить Discord с DLL для чтения громкости.' }
   } finally {
      $env:PHOENIX_HOME = $oldHome
      $env:SUNBIRD_DEVTOOLS = $oldDevTools
   }
}

function Read-Volume([string]$Owner, [string]$Participant) {
   $listener = Get-NetTCPConnection -LocalAddress 127.0.0.1 -LocalPort 4242 -State Listen -ErrorAction SilentlyContinue
   if (-not $listener) { throw 'Порт DevTools 4242 недоступен. Для чтения запускайте Discord через этот сценарий.' }
   $client = Get-Process -Id $listener.OwningProcess
   if ($client.Path -ne $discordExe) { throw 'Порт DevTools занят другим процессом.' }
   if ($client.Modules.FileName -notcontains $dll) { throw 'Discord не загрузил проверенную DLL getter.' }
   $request = @{
      Uri = 'http://127.0.0.1:4242/eval'
      Method = 'Post'
      Headers = @{ 'X-Sunbird-Token' = (Get-Content -LiteralPath $tokenFile -Raw).Trim() }
      ContentType = 'text/plain'
      Body = "JSON.stringify(phoenix.native.volumeCommandRead('$Owner','$Participant'))"
      TimeoutSec = 10
   }
   $raw = (Invoke-WebRequest @request).Content | ConvertFrom-Json
   if ($raw -is [string]) { $raw = $raw | ConvertFrom-Json }
   if ($raw -isnot [ValueType] -or $raw -is [bool] -or
      -not [double]::IsFinite([double]$raw) -or $raw -lt 0 -or $raw -gt 200) {
      throw 'Getter пока не вернул штатную громкость.'
   }
   return [double]$raw
}

function Read-DiscordId([string]$Prompt) {
   $id = (Read-Host $Prompt).Trim()
   $parsed = [uint64]0
   if ($id -notmatch '^[1-9][0-9]{0,19}$' -or -not [uint64]::TryParse($id, [ref]$parsed)) {
      throw 'ID должен быть положительным целым числом.'
   }
   return $id
}

$owner = Read-DiscordId 'Свой Discord User ID'
$participant = Read-DiscordId 'Discord User ID участника'
if ($owner -eq $participant) { throw 'Введите ID другого участника.' }
$null = Read-Host 'С включённой сетью полностью закройте Discord через трей и нажмите Enter'
Start-GetterClient
$null = Read-Host 'Дождитесь загрузки аккаунта. Запомните исходный процент участника и нажмите Enter'
$original = Read-Volume $owner $participant
$percent = if ([Math]::Abs($original - 14.358729) -lt 0.001) { 200 } else { 50 }
$expected = if ($percent -eq 200) { 199.52623 } else { 14.358729 }
try {
   $null = Read-Host "Установите участнику $percent% штатным ползунком и нажмите Enter"
   $online = Read-Volume $owner $participant
   if ([Math]::Abs($online - $expected) -ge 0.001) { throw 'Штатное значение перед перезапуском не совпало с выбранным процентом.' }
   Write-Host "До перезапуска — raw=$online"

   $null = Read-Host 'Полностью закройте Discord. Отключите интернет на этом ПК, затем нажмите Enter'
   Start-GetterClient
   $null = Read-Host 'Дождитесь запуска клиента без интернета. Оставьте сеть отключённой и нажмите Enter'
   try {
      $offline = Read-Volume $owner $participant
      $matches = [Math]::Abs($offline - $online) -lt 0.001
      Write-Host "После перезапуска без сети — raw=$offline; matches=$matches"
   } catch {
      Write-Warning 'После запуска без сети getter недоступен. Результат проверки хранения неопределён.'
   }

   if ($ObserveSync) {
      $null = Read-Host 'Включите интернет на этом ПК. Когда аккаунт загрузится, нажмите Enter. Громкость пока не меняйте'
      $reconnected = Read-Volume $owner $participant
      $matches = [Math]::Abs($reconnected - $online) -lt 0.001
      Write-Host "После возврата интернета — raw=$reconnected; matchesBeforeRestart=$matches"

      do {
         $answer = (Read-Host "На другом устройстве откройте тот же аккаунт и проверьте ползунок этого участника. Видно значение $percent%? Введите да, нет или пропуск").Trim()
      } until ($answer -in 'да', 'нет', 'пропуск')
      Write-Host "Исходящая синхронизация — на втором клиенте видно $percent%: $answer"
      $remoteExpected = $null
      if ($answer -ne 'пропуск') {
         $remotePercent = if ([Math]::Abs($reconnected - 14.358729) -lt 0.001) { 200 } else { 50 }
         $remoteExpected = if ($remotePercent -eq 200) { 199.52623 } else { 14.358729 }
         $null = Read-Host "Вне голосового звонка выставьте $remotePercent% на втором клиенте. После синхронизации нажмите Enter"
         $remote = Read-Volume $owner $participant
         $matches = [Math]::Abs($remote - $remoteExpected) -lt 0.001
         Write-Host "После изменения на втором клиенте — raw=$remote; matchesRemote=$matches"

         $null = Read-Host 'На этом ПК войдите в голосовой звонок с участником и нажмите Enter'
         $inCall = Read-Volume $owner $participant
         Write-Host "В звонке до обновления — raw=$inCall"
         $remotePercent = if ([Math]::Abs($inCall - 14.358729) -lt 0.001) { 200 } else { 50 }
         $remoteExpected = if ($remotePercent -eq 200) { 199.52623 } else { 14.358729 }
         $null = Read-Host "Не выходя из звонка на этом ПК, выставьте $remotePercent% на втором клиенте. После синхронизации нажмите Enter"
         $beforeOnlineRestart = $null
         try {
            $beforeOnlineRestart = Read-Volume $owner $participant
            $matches = [Math]::Abs($beforeOnlineRestart - $remoteExpected) -lt 0.001
            Write-Host "В звонке после обновления — raw=$beforeOnlineRestart; matchesRemote=$matches"
         } catch {
            Write-Warning 'Чтение во время звонка недоступно. После онлайн-перезапуска значение сравним с выбранным на втором клиенте.'
         }
      } else {
         $beforeOnlineRestart = $reconnected
      }

      $null = Read-Host 'Завершите звонок, полностью закройте Discord через трей и нажмите Enter. Интернет оставьте включённым'
      Start-GetterClient
      $null = Read-Host 'Дождитесь загрузки аккаунта после запуска онлайн и нажмите Enter'
      $afterOnlineRestart = Read-Volume $owner $participant
      Write-Host "После перезапуска онлайн — raw=$afterOnlineRestart"
      if ($null -ne $beforeOnlineRestart) {
         $matches = [Math]::Abs($afterOnlineRestart - $beforeOnlineRestart) -lt 0.001
         Write-Host "Совпадает с чтением перед перезапуском — $matches"
      }
      if ($null -ne $remoteExpected) {
         $matches = [Math]::Abs($afterOnlineRestart - $remoteExpected) -lt 0.001
         Write-Host "Совпадает с последним выбором на втором клиенте — $matches"
      }
   }
} finally {
   Write-Host 'Включите интернет и верните участнику исходный процент через штатный ползунок.'
}
