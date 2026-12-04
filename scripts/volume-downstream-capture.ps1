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
if (-not $process.Count) { throw 'Start the existing v8 test client first.' }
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

# Static-only capture of both verified post-clamp call targets.
Write-Host 'Reading downstream volume consumers'
$report = Invoke-NativeJson @'
(() => {
    const n=phoenix.native;
    const base=parseInt(n.base,16),rva=x=>"+0x"+x.toString(16);
    const addr=l=>parseInt(l.split(" ")[0],16);
    const seen=new Set(),results=[],edges=[];
    const roots=["+0xaf8d06b","+0x8b2bb90"];
    const queue=roots.map(at=>({at,depth:0}));
    const maxFunctions=28;
    let budget=12000;
    while(queue.length&&results.length<maxFunctions&&budget>0){
        const {at,depth}=queue.shift();
        const bounds=n.fn(at);
        const start=bounds?bounds[0]:at;
        if(seen.has(start))continue;
        seen.add(start);
        const end=bounds?parseInt(bounds[1],16):Infinity;
        let cursor=parseInt(start,16),code=[],complete=false;
        const maxChunks=depth===0?16:depth===1?4:2;
        for(let i=0;i<maxChunks&&cursor<end&&budget>0;i++){
            const chunk=n.dis(rva(cursor),bounds?500:12);
            if(!chunk.length)break;
            const inside=chunk.filter(x=>addr(x)<end);
            if(!bounds){code.push(...inside);break;}
            if(inside.length<chunk.length){code.push(...inside);complete=true;break;}
            const last=addr(chunk[chunk.length-1]);
            if(last<=cursor)break;
            code.push(...chunk.slice(0,-1));cursor=last;
        }
        budget-=code.length;
        const calls=[];
        for(let i=0;i<code.length;i++){
            const l=code[i];
            const m=l.match(/^\+0x[0-9a-f]+\s+(call|jmp)\s+(?:short\s+)?([0-9a-f]{8,16})h\b/i);
            if(!m)continue;
            const target=parseInt(m[2],16)-base;
            if(target<0||target>=0x20000000)continue;
            if(m[1]==="jmp"&&target>=parseInt(start,16)&&target<end)continue;
            const dst=rva(target);
            const context=code.slice(Math.max(0,i-12),i+3);
            // Rank by nearby float/volume field transport; this is a heuristic,
            // not dataflow proof. Always include all direct root call metadata.
            const float=context.some(x=>/\b(?:movss|movaps\s+xmm[0-3],xmm[4-9]|movd\s+xmm|mulss|divss|minss|maxss|cvtss2sd)\b/i.test(x));
            const item={site:l.split(" ")[0],target:dst,kind:m[1],floatNearby:float,context};
            calls.push(item);
            edges.push({from:start,to:dst,site:item.site,depth,floatNearby:float});
        }
        const hints=code.filter(l=>/\b(?:minss|maxss|minsd|maxsd|mulss|mulsd|divss|divsd|ucomiss|comiss|cvtss2sd|cvtsd2ss)\b/i.test(l));
        const constants=[];
        for(const l of hints.concat(code.filter(x=>/\bmovs[sd]\s+xmm\d+,\[/i.test(x)))){
            const m=l.match(/\[([0-9a-f]{8,16})h\]/i);
            if(!m)continue;
            const dst=parseInt(m[1],16)-base;
            if(dst<0||dst>=0x20000000)continue;
            const size=/\b(?:movsd|minsd|maxsd|mulsd|divsd)\b/i.test(l)?8:4;
            const raw=n.read(rva(dst),size);
            if(!raw)continue;
            const bytes=raw.trim().split(/\s+/).map(x=>parseInt(x,16));
            if(bytes.length!==size)continue;
            const view=new DataView(Uint8Array.from(bytes).buffer);
            const value=size===8?view.getFloat64(0,true):view.getFloat32(0,true);
            constants.push({site:l.split(" ")[0],at:rva(dst),raw,value:Number.isFinite(value)?value:null});
        }
        const refs=depth===0?n.refs(start):null;
        results.push({at:start,depth,bounds:bounds||null,complete,code,calls,hints,constants,refs});
        if(depth<2){
            const ordered=calls.slice().sort((a,b)=>Number(b.floatNearby)-Number(a.floatNearby));
            for(const call of ordered){
                if(depth===1&&!call.floatNearby)continue;
                if(!seen.has(call.target)&&!queue.some(q=>q.at===call.target))
                    queue.push({at:call.target,depth:depth+1});
            }
        }
    }
    return {roots,functions:results,edges,pending:queue,
        limitations:"Bounded static decode only; float-nearby call ranking is heuristic. No runtime execution, mutation, target identity, or gain proof."};
})()
'@
$output = Join-Path (Get-Location) 'volume-downstream-capture.json'
$report | ConvertTo-Json -Depth 30 | Set-Content -LiteralPath $output -Encoding utf8
Write-Host "Report: $output"
