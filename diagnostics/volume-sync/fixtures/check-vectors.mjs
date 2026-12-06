// Offline synthetic fixture validator and candidate; no production codec or live input.
import { readFileSync } from "node:fs";
function checkVectors(vectors) {
   // Deliberately restricted synthetic fixture subset, not a general protobuf codec.
   const fromHex = s => {
      if (!/^(?:[0-9a-f]{2})*$/i.test(s)) throw Error("bad hex");
      return Uint8Array.from(s.match(/../g) || [], x => parseInt(x, 16));
   };
   const hex = b => Array.from(b, x => x.toString(16).padStart(2, "0")).join("");
   const assert = (ok, label) => { if (!ok) throw Error(label); };
   const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
   function fields(b, start = 0, end = b.length) {
      let p = start;
      const out = [];
      function read() {
         let n = 0, factor = 1;
         for (let i = 0; i < 5; i++) {
            if (p >= end) throw Error("truncated varint");
            const x = b[p++];
            n += (x & 127) * factor;
            if (x < 128) return n;
            factor *= 128;
         }
         throw Error("varint exceeds fixture subset");
      }
      while (p < end) {
         const t = read(), id = Math.floor(t / 8), w = t % 8;
         if (!id || id > 0x1fffffff) throw Error("invalid field");
         let a = p, z;
         if (w === 0) { read(); z = p; }
         else if (w === 1) z = p + 8;
         else if (w === 5) z = p + 4;
         else if (w === 2) { const n = read(); a = p; z = p + n; }
         else throw Error("unsupported fixture wire");
         if (z > end) throw Error("truncated field");
         out.push({id, w, a, z});
         p = z;
      }
      return out;
   }
   function locate(b) {
      const out = [], seen = new Set();
      const top = fields(b).filter(x => x.id === 16);
      if (!top.length) return out;
      if (top.length !== 1 || top[0].w !== 2) throw Error("ambiguous audio field");
      for (const a of fields(b, top[0].a, top[0].z)) {
         if (a.id !== 1 && a.id !== 2) continue;
         if (a.w !== 2) throw Error("bad map wire");
         const e = fields(b, a.a, a.z);
         const keys = e.filter(x => x.id === 1), vals = e.filter(x => x.id === 2);
         if (keys.length !== 1 || keys[0].w !== 1 || vals.length !== 1 || vals[0].w !== 2)
            throw Error("ambiguous map entry");
         const k = keys[0];
         if (b.slice(k.a + 1, k.z).some(x => x !== 0)) throw Error("fixture key outside subset");
         const identity = `${a.id}:${b[k.a]}`;
         if (seen.has(identity)) throw Error("duplicate fixture key");
         seen.add(identity);
         const vs = fields(b, vals[0].a, vals[0].z).filter(x => x.id === 2);
         if (vs.length > 1 || vs.some(x => x.w !== 5)) throw Error("ambiguous volume");
         if (vs.length) {
            const v = vs[0];
            const n = new DataView(b.buffer, b.byteOffset + v.a, 4).getFloat32(0, true);
            if (!Number.isFinite(n) || n < 0) throw Error("invalid fixture volume");
            out.push({kind:a.id, key:b[k.a], value:n, offset:v.a});
         }
      }
      return out;
   }
   // Only invoked below with checked-in synthetic fixture bytes. Validate the
   // entire supported subset before creating a modified copy.
   function candidate(input) {
      const locations = locate(input);
      const output = input.slice();
      const view = new DataView(output.buffer, output.byteOffset, output.byteLength);
      for (const field of locations) {
         if (field.value > 200) view.setFloat32(field.offset, 200, true);
      }
      return output;
   }
   const lines = [];
   for (const v of vectors.outgoing) {
      const a = fromHex(v.input_hex), b = fromHex(v.expected_hex);
      const x = locate(a), y = locate(b);
      const tuples = ls => ls.map(q => [q.kind, q.key, q.value]);
      assert(same(tuples(x), v.expected_input_volumes), v.name + " input");
      assert(same(tuples(y), v.expected_output_volumes), v.name + " expected");
      assert(a.length === b.length && x.length === y.length, v.name + " length");
      const allowed = new Set();
      for (let i = 0; i < x.length; i++) {
         assert(x[i].offset === y[i].offset && x[i].key === y[i].key && x[i].kind === y[i].kind,
            v.name + " location");
         assert(y[i].value === Math.min(x[i].value, 200), v.name + " cap");
         if (x[i].value > 200) for (let j = 0; j < 4; j++) allowed.add(x[i].offset + j);
      }
      for (let i = 0; i < a.length; i++)
         assert(a[i] === b[i] || allowed.has(i), v.name + " unrelated byte changed");
      const output = candidate(a);
      assert(hex(output) === v.expected_hex, v.name + " candidate vs golden");
      assert(hex(a) === v.input_hex, v.name + " input mutated");
      assert(hex(candidate(output)) === v.expected_hex, v.name + " idempotence");
      lines.push("PASS " + v.name);
   }
   for (const v of vectors.uncertain_or_invalid) {
      const input = fromHex(v.input_hex);
      let rejected = false;
      try { candidate(input); } catch { rejected = true; }
      assert(rejected, v.name + " should be outside approved fixture subset");
      assert(hex(input) === v.input_hex, v.name + " rejected input mutated");
      lines.push("PASS fixture rejection: " + v.name);
   }
   return lines;
}
// Synthetic decision oracle only. Evidence flags are assumptions in fixtures,
// never derived from actual Phoenix traffic. Unresolved means do not arm.
function incomingDecision(c) {
   if (!c.nativeKnown || !c.sameAccount || !c.sameContext || !c.sameTarget || !c.sameSession)
      return "unresolved";
   if (!Number.isFinite(c.local) || c.local < 0 ||
       (c.incoming !== null && (!Number.isFinite(c.incoming) || c.incoming < 0 || c.incoming > 200)))
      return "unresolved";
   if (c.source === "local") return "native-local";
   if (c.incoming === null) return "native-no-volume";
   if (c.local <= 200) return "native-stock";
   if (c.source === "proven-current-echo" && c.incoming === 200) return "preserve-native-volume";
   return "unresolved";
}
function checkIncoming(vectors) {
   const lines = [];
   for (const {name, facts, expected} of vectors.incoming_decision_fixtures) {
      const before = JSON.stringify(facts);
      if (incomingDecision(facts) !== expected) throw Error(name + " decision");
      if (JSON.stringify(facts) !== before) throw Error(name + " facts changed");
      lines.push("PASS incoming contract: " + name);
   }
   return lines;
}
const vectors=JSON.parse(readFileSync(new URL("./vectors.json",import.meta.url),"utf8"));
for(const line of checkVectors(vectors)) console.log(line);

for(const line of checkIncoming(vectors)) console.log(line);
