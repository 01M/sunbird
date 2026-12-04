# VolumeBooster research: build 2383 only. No gain changes or updates.
[CmdletBinding()]
param([ValidateRange(5,30)][int]$CaptureSeconds = 12)

$ErrorActionPreference = 'Stop'
$root = Join-Path $env:LOCALAPPDATA 'DiscordPhoenix'
$exe = Join-Path $root 'app\Discord.exe'
$expected = '2A88FBC673A73937C3995C189B8127B3477AFEE468479BBF14D9C30D1E0A2945'
if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ne $expected) {
    throw 'Unexpected Phoenix executable. Do not reuse build-specific addresses.'
}
$process = @(Get-Process -Name Discord -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -eq $exe })
if (-not $process.Count) { throw 'Start the existing v6 test client first.' }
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
function Get-Hooks {
    foreach ($hook in (Invoke-NativeJson 'phoenix.native.hooks()')) { $hook }
}
function Get-Snapshot {
    foreach ($e in (Invoke-RestMethod -Uri "$endpoint/events?limit=256" -Headers $headers -TimeoutSec 5)) { $e }
}
$state = Invoke-Native 'phoenix.native.volumeBoostProbe("status")'
if ($state -notmatch 'audio probe:' -or $state -match 'unavailable') {
    throw "Unexpected probe status: $state"
}
if ($state -match 'armed|burst;') {
    throw 'Cancel the active volume probe and restore stock volume before tracing.'
}

$targets = @('+0xaf8af33', '+0xe495fad')
$observed = @{}
$hookIds = @{}
$before = @(Get-Hooks)
$owned = [System.Collections.Generic.List[string]]::new()
function Collect-Events([string]$Phase) {
    foreach ($e in (Get-Snapshot)) {
        if ($e.source -ne 'native' -or $e.at -notin $targets) { continue }
        $id = $hookIds[$e.at]
        if ($null -eq $id -or $e.hook -ne $id) { continue }
        $tag = $null
        $value = $null
        # Producer R8 points to the 96-byte record. Export no raw arguments,
        # record bytes, user IDs, authentication material or unrelated events.
        if ($e.at -eq '+0xaf8af33' -and $e.peek[2]) {
            $b = [byte[]]($e.peek[2].Trim() -split '\s+' |
                ForEach-Object { [Convert]::ToByte($_,16) })
            if ($b.Length -ge 8) {
                $tag = ('0x{0:x2}' -f $b[0])
                if ($b[0] -eq 0x27) {
                    $v = [BitConverter]::ToSingle($b,4)
                    if ([float]::IsFinite($v)) { $value = $v }
                }
            }
        }
        # The ring has no unique sequence. Do not count repeated snapshots.
        $key = "$Phase|$($e.at)|$($e.caller)|$($e.thread)|$tag|$value"
        $observed[$key] = [ordered]@{
            phase=$Phase; at=$e.at; caller=$e.caller
            thread=$e.thread; tag=$tag; volume=$value
        }
    }
}

$initial = @()
$idle = @()
$final = @()
$cleanup = @()
try {
    # Replace only these three named research hooks if left over.
    foreach ($old in $before) {
        if ($old.at -in $targets) {
            $removed = Invoke-NativeJson "phoenix.native.unhook($($old.id))"
            if (-not $removed) { throw "Could not remove previous hook $($old.id)" }
        }
    }
    foreach ($addr in $targets) {
        $owned.Add($addr)
        $id = Invoke-NativeJson "phoenix.native.hook('$addr', 32)"
        $hookIds[$addr] = [int]$id
    }
    $initial = @(Get-Hooks | Where-Object at -in $targets)
    Write-Host 'Keep volume unchanged for the idle baseline.'
    1..4 | ForEach-Object {
        Collect-Events 'idle'
        Start-Sleep -Milliseconds 250
    }
    $idle = @(Get-Hooks | Where-Object at -in $targets)
    Write-Host "NOW: change ONE user's volume from 100% to about 150% once. Do not arm the probe."
    $watch = [Diagnostics.Stopwatch]::StartNew()
    while ($watch.Elapsed.TotalSeconds -lt $CaptureSeconds) {
        Collect-Events 'interaction'
        Start-Sleep -Milliseconds 200
    }
    $final = @(Get-Hooks | Where-Object at -in $targets)
} finally {
    foreach ($item in (Get-Hooks | Where-Object at -in $owned)) {
        try {
            $ok = Invoke-NativeJson "phoenix.native.unhook($($item.id))"
            $cleanup += [ordered]@{at=$item.at;removed=$ok}
        } catch { $cleanup += [ordered]@{at=$item.at;removed=$false;error=$_.Exception.Message} }
    }
}

$callers = @($observed.Values |
    Where-Object { $_.at -eq '+0xe495fad' -and $_.caller -match '^\+0x[0-9a-f]+$' } |
    ForEach-Object { $_.caller } | Sort-Object -Unique | Select-Object -First 8)
$callerJson = ConvertTo-Json -InputObject @($callers) -Compress
$receiver = Invoke-NativeJson @"
(() => {
    const n=phoenix.native;
    return ($callerJson).map(at => {
        const bounds=n.fn(at);
        const limit=bounds ? parseInt(bounds[1],16) : Infinity;
        const after=n.dis(at,180).filter(x=>parseInt(x.split(' ')[0],16)<limit);
        const start=bounds?bounds[0]:at;
        const refs=n.refs(start);
        return {at,bounds:bounds||null,after,refs:{code:refs.code.slice(0,20),pointers:refs.pointers.slice(0,12)}};
    });
})()
"@

# Reuse known independent string hits; decode valid instruction boundaries
# from each function entry, then select nearby code rather than an arbitrary
# byte offset in the middle of an x86 instruction.
Write-Host 'Receiver wrapper and static cross references'
$wrapper = Invoke-NativeJson @'
(() => {
    const n=phoenix.native;
    const at="+0xe495fad";
    const bounds=n.fn(at);
    const refs=n.refs(at);
    return {at,bounds,code:n.dis(at,100).filter(x=>parseInt(x.split(' ')[0],16)<parseInt(bounds[1],16)),refs};
})()
'@
Write-Host 'Engine anchor contexts'
$anchors = Invoke-NativeJson @'
(() => {
    const n=phoenix.native;
    const base=parseInt(n.base,16);
    const addr=x=>parseInt(x,16);
    const rva=x=>"+0x"+x.toString(16);
    const items=[
        ["SetUserVolume","+0x171f32d3","+0x1061d400","+0x1061e0c8"],
        ["voice_engine","+0x15edca30","+0x6d89548","+0x6d89c69"],
        ["voice_engine","+0x15edca30","+0x6d89548","+0x6d8a07d"],
        ["voice_engine","+0x15edca30","+0x6dce8ce","+0x6dcf3ff"],
        ["voice_engine","+0x15edccfb","+0x6dce8ce","+0x6dcf443"],
        ["voice_engine","+0x16296e20","+0x8a5b99a","+0x8a5ba23"],
        ["voice_engine","+0x16bfcf30","+0xdc564a2","+0xdc57ba1"],
        ["voice_engine","+0x16bfcf3c","+0xdc564a2","+0xdc57cc5"],
        ["voice_engine","+0x16bfcf3c","+0xdc564a2","+0xdc57d0d"]
    ];
    const cache={};
    function decode(fn){
        if(cache[fn])return cache[fn];
        const bounds=n.fn(fn);
        if(!bounds)return {bounds:null,lines:[],complete:false};
        const end=addr(bounds[1]);
        let cursor=addr(bounds[0]),lines=[],complete=false;
        for(let round=0;round<16&&cursor<end;round++){
            const chunk=n.dis(rva(cursor),500);
            if(!chunk.length)break;
            // Keep the last instruction as the next chunk's starting boundary.
            const inside=chunk.filter(x=>addr(x.split(" ")[0])<end);
            if(inside.length<chunk.length){lines.push(...inside);complete=true;break;}
            const last=addr(chunk[chunk.length-1].split(" ")[0]);
            if(last<=cursor)break;
            lines.push(...chunk.slice(0,-1));
            cursor=last;
        }
        return cache[fn]={bounds,lines,complete};
    }
    return items.map(([query,at,fn,site])=>{
        const decoded=decode(fn);
        const i=decoded.lines.findIndex(x=>x.startsWith(site+" "));
        const raw=n.readStr(rva(addr(at)-64),160)||"";
        // Static image bytes only; printable context identifies source names.
        const label=raw.replace(/[^\x20-\x7e]/g," ");
        const nearby=i<0?[]:decoded.lines.slice(Math.max(0,i-24),i+35);
        const hints=decoded.lines.filter(x=>/\b(cmp|sub|test)\b.*(?:27h|0C8h)|\b(minss|minsd|maxss|maxsd|mulss|mulsd)\b/i.test(x)).slice(0,60);
        return {query,at,fn,site,label,bounds:decoded.bounds,complete:decoded.complete,nearby,hints};
    });
})()
'@
$modules = @($process | ForEach-Object {
    $_.Modules | Where-Object { $_.ModuleName -match 'voice|audio|webrtc|media|opus|discord|rtc' } |
        Select-Object -ExpandProperty ModuleName
} | Sort-Object -Unique)
$report = [ordered]@{
    fingerprint=$expected; initial=$initial; idle=$idle; final=$final
    observations=@($observed.Values | Sort-Object phase,at,caller)
    cleanup=$cleanup; receiver=$receiver; wrapper=$wrapper; engineContexts=$anchors
    moduleNames=$modules
    limitations='Entry observations only; distinct snapshot observations are not hit counts or causal pairings. Static context may be incomplete. No receiver output, PCM or gain measurement.'
}
$output = Join-Path (Get-Location) 'volume-engine-capture.json'
$report | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath $output -Encoding utf8
Write-Host "Report: $output"
