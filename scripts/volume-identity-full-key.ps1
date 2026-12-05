# VolumeBooster research: build 2383 only. Temporary observation hooks only; no gain substitutions.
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
$ready=(Invoke-NativeJson '({ready:typeof phoenix.native.volumeIdentityHook==="function"})').ready
if(-not $ready){throw 'Нужна новая минимальная DLL с SUNBIRD_VOLUME_IDENTITY_TRACE=1.'}
$targets=@(
    @{at='+0x6067f70';stage='map'},
    @{at='+0x86b2a10';stage='constructor'},
    @{at='+0x7040c50';stage='hash'}
)
$sites=@($targets | ForEach-Object at)
foreach($pair in @(@{site='+0x59cc23e';target=0x6067f70},@{site='+0xfae81ca';target=0x7040c50})){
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
    @{name='B2';instruction='Снова второй (B)'}
)
$results=[System.Collections.Generic.List[object]]::new()
$output=Join-Path (Get-Location) 'volume-identity-full-key.json'
function Save-Report {
    [ordered]@{
        build=2383;mode='stock';phases=$results.ToArray()
        limitations='Process-randomized equality aliases of bounded live key contents and parsed decimal u64, not raw IDs. Hash collisions possible. Native-map key semantic type not established. Observations bounded and phase-labeled, not exact per-command correlation or reconnect/leaf proof. No gain changes.'
    } | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
Write-Host 'Два разных человека в одном звонке. Меняй громкость совсем немного, любые проценты. A/B/A/B.'
foreach($phase in $phases){
    Write-Host ""
    Write-Host "$($phase.name): $($phase.instruction)"
    [void](Read-Host 'Enter для начала записи')
    if(@(Get-Hooks | Where-Object at -in $sites).Count){throw 'Existing target observer found.'}
    $before=@(Get-Snapshot | Where-Object source -eq 'volumeIdentity' | ForEach-Object {[long]$_.seq})
    $floor=if($before.Count){($before | Measure-Object -Maximum).Maximum}else{0}
    $ids=@{}
    $events=[System.Collections.Generic.List[object]]::new()
    $cleanup=[System.Collections.Generic.List[object]]::new()
    $counts=@()
    $errorStage=$null
    try {
        foreach($t in $targets){
            $ids[$t.at]=(Invoke-NativeJson "({id:phoenix.native.volumeIdentityHook('$($t.at)',64,'$($t.stage)')})").id
        }
        Write-Host "ЗАПИСЬ ИДЁТ: $($phase.instruction). Перейди в Discord, немного измени его громкость."
        [void](Read-Host 'Вернись сюда и нажми Enter после изменения')
        foreach($e in (Get-Snapshot)){
            if($e.source -ne 'volumeIdentity' -or $e.at -notin $sites -or $e.hook -ne $ids[$e.at] -or [long]$e.seq -le $floor){continue}
            # Whitelist the sanitized fields even though this event type
            # never exports raw arguments or key bytes.
            $key=if($e.key){@{length=$e.key.length;decimal=$e.key.decimal;bytes_alias=$e.key.bytes_alias;number_alias=$e.key.number_alias}}else{$null}
            $events.Add(@{seq=$e.seq;stage=$e.stage;at=$e.at;caller=$e.caller;map_key=$e.map_key;key=$key;value=$e.value})
        }
        $counts=@(Get-Hooks | Where-Object at -in $sites | ForEach-Object {@{at=$_.at;hits=$_.hits;possiblyCapped=($_.hits -ge 64)}})
    } catch {
        $errorStage='capture failed'
        Write-Warning 'Capture failed; cleanup will run.'
    } finally {
        foreach($at in $ids.Keys){
            try{$ok=(Invoke-NativeJson "({removed:phoenix.native.unhook($($ids[$at]))})").removed;$cleanup.Add(@{at=$at;removed=$ok})}
            catch{$cleanup.Add(@{at=$at;removed=$false})}
        }
    }
    $results.Add(@{phase=$phase.name;events=@($events.ToArray() | Sort-Object seq);counts=$counts;cleanup=$cleanup.ToArray();error=$errorStage})
    Save-Report
    Write-Host "$($phase.name): $($events.Count) записей"
    if($errorStage -or @($cleanup | Where-Object {-not $_.removed}).Count){throw 'Capture or cleanup incomplete; restart client if an observer remains.'}
}
Write-Host "Report: $output"
