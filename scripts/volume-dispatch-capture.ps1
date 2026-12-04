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

# Static-only capture: no hooks, no volume changes, no process launches.
Write-Host 'Reading the receiver dispatcher and its direct caller'
$dispatch = Invoke-NativeJson @'
(() => {
    const n=phoenix.native;
    const base=parseInt(n.base,16);
    const rva=x=>"+0x"+x.toString(16);
    const number=x=>parseInt(x,16);
    const cache={};
    function decode(at,maxChunks){
        const bounds=n.fn(at);
        if(!bounds)return {at,bounds:null,complete:false,code:[]};
        if(cache[bounds[0]])return cache[bounds[0]];
        const end=number(bounds[1]);
        let cursor=number(bounds[0]),code=[],complete=false;
        for(let i=0;i<maxChunks&&cursor<end;i++){
            const chunk=n.dis(rva(cursor),500);
            if(!chunk.length)break;
            const inside=chunk.filter(x=>number(x.split(" ")[0])<end);
            if(inside.length<chunk.length){code.push(...inside);complete=true;break;}
            const last=number(chunk[chunk.length-1].split(" ")[0]);
            if(last<=cursor)break;
            code.push(...chunk.slice(0,-1));
            cursor=last;
        }
        return cache[bounds[0]]={at,bounds,complete,code};
    }
    const root=decode("+0xf04bce7",48);
    const receiver=decode("+0xe496233",8);
    const refs=n.refs("+0xf04bce7");
    const returnIndex=root.code.findIndex(x=>x.startsWith("+0xf04c1e6 "));
    // Scan the full decoded body for tag discriminants, jump tables and
    // scalar float instructions. These are navigation hints, not proof.
    const hints=root.code.filter(x=>/\b(cmp|sub|add|test|push)\b.*(?:\b34h\b|\b27h\b)|\b(minss|minsd|maxss|maxsd|mulss|mulsd|divss|divsd)\b|\bjmp r[a-z0-9]+\b/i.test(x));
    const parents=[];
    const seen=new Set();
    for(const ref of refs.code){
        if(!ref.fn||seen.has(ref.fn)||parents.length>=4)continue;
        seen.add(ref.fn);
        const d=decode(ref.fn,16);
        const i=d.code.findIndex(x=>x.startsWith(ref.at+" "));
        parents.push({site:ref.at,bounds:d.bounds,complete:d.complete,
            nearby:i<0?[]:d.code.slice(Math.max(0,i-24),i+120)});
    }
    return {root,receiver,refs,returnIndex,hints,parents};
})()
'@

Write-Host 'Checking for an out-of-process media engine'
# Enumerate process names, parent relationships, executable names and module
# names only. Do not query or export command lines or environment variables.
$all = @(Get-CimInstance Win32_Process -Property Name,ProcessId,ParentProcessId,ExecutablePath)
$ids = [System.Collections.Generic.HashSet[uint32]]::new()
foreach ($p in $process) { [void]$ids.Add([uint32]$p.Id) }
do {
    $changed = $false
    foreach ($p in $all) {
        if ($ids.Contains([uint32]$p.ParentProcessId) -and $ids.Add([uint32]$p.ProcessId)) {
            $changed = $true
        }
    }
} while ($changed)
$mediaProcesses = foreach ($p in $all) {
    $related = $ids.Contains([uint32]$p.ProcessId)
    if (-not $related -and $p.Name -notmatch 'discord|phoenix|discord_media') { continue }
    $mods = @()
    $moduleError = $null
    try {
        $live = Get-Process -Id $p.ProcessId -ErrorAction Stop
        $mods = @($live.Modules | Select-Object -ExpandProperty ModuleName | Sort-Object -Unique)
    } catch { $moduleError = $_.Exception.GetType().Name }
    [ordered]@{
        name=$p.Name; pid=$p.ProcessId; parentPid=$p.ParentProcessId
        descendant=$related
        executableName=if($p.ExecutablePath){[IO.Path]::GetFileName($p.ExecutablePath)}else{$null}
        modules=$mods; moduleError=$moduleError
    }
}
$installFiles = @(Get-ChildItem -LiteralPath (Join-Path $root 'app') -Recurse -File |
    Where-Object { $_.Extension -in '.dll','.exe' } |
    ForEach-Object { $_.Name } | Sort-Object -Unique)

$report = [ordered]@{
    fingerprint=$expected; dispatch=$dispatch
    mediaProcesses=@($mediaProcesses); installExecutableNames=$installFiles
    limitations='Static decode and local process inventory only; no hooks or volume writes. Process/module availability can change. OOP media strings do not prove feature activation.'
}
$output = Join-Path (Get-Location) 'volume-dispatch-capture.json'
$report | ConvertTo-Json -Depth 30 | Set-Content -LiteralPath $output -Encoding utf8
Write-Host "Report: $output"
