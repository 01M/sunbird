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

# Read-only navigation of observed dispatch tables in fingerprinted build.
Write-Host 'Resolving outer event and nested command branches'
$report = Invoke-NativeJson @'
(() => {
    const n=phoenix.native;
    const base=parseInt(n.base,16);
    const rva=x=>"+0x"+x.toString(16);
    const address=l=>parseInt(l.split(" ")[0],16);
    const root=n.fn("+0xf04bce7");
    if(!root||root[0]!=="+0xf04bce7"||root[1]!=="+0xf04f826")
        throw Error("Unexpected dispatcher bounds");
    const start=parseInt(root[0],16),end=parseInt(root[1],16);
    let code=[],cursor=start,complete=false;
    for(let i=0;i<32&&cursor<end;i++){
        const chunk=n.dis(rva(cursor),500);
        if(!chunk.length)break;
        const inside=chunk.filter(x=>address(x)<end);
        if(inside.length<chunk.length){code.push(...inside);complete=true;break;}
        const last=address(chunk[chunk.length-1]);
        if(last<=cursor)break;
        code.push(...chunk.slice(0,-1));cursor=last;
    }
    const index=new Map(code.map((line,i)=>[address(line),i]));
    function entry(table,idx){
        const t=parseInt(table,16);
        const raw=n.read(rva(t+4*idx),4);
        if(!raw)throw Error("Unreadable table entry "+table);
        const b=raw.trim().split(/\s+/).map(x=>parseInt(x,16));
        if(b.length!==4)throw Error("Invalid table entry");
        const delta=b[0]|(b[1]<<8)|(b[2]<<16)|(b[3]<<24);
        const target=t+delta;
        if(!index.has(target))throw Error("Table target is not a decoded dispatcher instruction: "+rva(target));
        return {table,index:idx,raw,delta,target:rva(target)};
    }
    const outer=entry("+0x16eb8f14",0x34-0x2f);
    const inner=entry("+0x16eb8f70",0x27);
    function targetOf(line){
        const m=line.match(/\b([0-9A-F]{8,16})h\b/i);
        return m?parseInt(m[1],16)-base:null;
    }
    // Explore direct intra-function branch edges. Do not guess indirect
    // targets, follow external jumps, or call any Discord function.
    function walk(entry,maxInstructions){
        const pending=[parseInt(entry.target,16)],visited=new Set(),blocks=[],calls=[],unresolved=[];
        let count=0;
        while(pending.length&&count<maxInstructions&&blocks.length<48){
            const at=pending.shift();
            if(visited.has(at)||!index.has(at))continue;
            let block=[],i=index.get(at);
            for(;i<code.length&&count<maxInstructions;i++){
                const line=code[i],a=address(line);
                if(visited.has(a))break;
                visited.add(a);count++;block.push(line);
                const op=line.trim().split(/\s+/)[1];
                if(op==="call"){
                    const dst=targetOf(line);
                    calls.push({site:rva(a),target:dst!==null?rva(dst):null,text:line});
                }
                if(op==="ret"||op==="ud2"||op==="int")break;
                if(op==="jmp"||(/^j[a-z]+$/.test(op)&&op!=="jmp")){
                    const dst=targetOf(line);
                    if(dst!==null&&index.has(dst))pending.push(dst);
                    else unresolved.push(line);
                    if(op!=="jmp"&&i+1<code.length)pending.push(address(code[i+1]));
                    break;
                }
            }
            if(block.length)blocks.push({at:rva(at),code:block});
        }
        return {entry,blocks,calls,unresolved,instructionCount:count,truncated:pending.length>0};
    }
    const outerPath=walk(outer,240),innerPath=walk(inner,700);
    // Inspect only the first eight distinct direct callees on the inner path.
    // These are candidates, not proven audio handlers.
    const callees=[],seen=new Set();
    for(const call of innerPath.calls){
        if(!call.target||seen.has(call.target)||callees.length>=8)continue;
        seen.add(call.target);
        const bounds=n.fn(call.target);
        const limit=bounds?parseInt(bounds[1],16):Infinity;
        const lines=n.dis(call.target,bounds?180:12).filter(l=>address(l)<limit);
        callees.push({site:call.site,target:call.target,bounds:bounds||null,code:lines});
    }
    return {root,decodeComplete:complete,outerPath,innerPath,callees,
        limitations:"Static branch exploration; no runtime validation of tag mapping or audio gain. Indirect jumps and external branches remain unresolved."};
})()
'@
$output = Join-Path (Get-Location) 'volume-tag-capture.json'
$report | ConvertTo-Json -Depth 30 | Set-Content -LiteralPath $output -Encoding utf8
Write-Host "Report: $output"
