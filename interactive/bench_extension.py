#!/usr/bin/env python3
"""Evaluate one fixed, import-free WebAssembly condition outside BAASH."""
# SPDX-License-Identifier: GPL-3.0-or-later
import json
import statistics
import subprocess
import tempfile
import time

# (module (func (export "show") (param i32) (result i32) local.get 0 i32.eqz))
# Same signature with a deliberate unreachable instruction for failure handling.
HOST = """
const header = '0061736d0100000001060160017f017f030201000708010473686f770000';
const ok = '0a070105002000450b';
const trap = '0a05010300000b';
function condition(body) {
    const m = new WebAssembly.Module(Buffer.from(header + body, 'hex'));
    if (WebAssembly.Module.imports(m).length !== 0) throw Error('unexpected imports');
    return new WebAssembly.Instance(m, {}).exports.show;
}
const show = condition(ok);
if (show(0) !== 1 || show(7) !== 0) throw Error('wrong result');
let caught = false;
try { condition(trap)(0) } catch (e) { caught = e instanceof WebAssembly.RuntimeError; }
if (!caught || show(0) !== 1) throw Error('failure isolation');
const start = process.hrtime.bigint();
let n = 0;
for (let i=0; i<100000; ++i) n += show(i & 1);
const ns = Number(process.hrtime.bigint() - start);
if (n !== 50000) throw Error('wrong sum');
console.log(JSON.stringify({version:process.version,ns}));
"""

with tempfile.TemporaryDirectory() as home:
    elapsed = []
    calls = []
    for _ in range(20):
        start = time.perf_counter_ns()
        p = subprocess.run(
            ["/usr/bin/node", "-e", HOST], check=True, capture_output=True,
            cwd=home, env={"HOME": home, "PATH": "/usr/bin:/bin"}, timeout=2
        )
        elapsed.append(round((time.perf_counter_ns() - start) / 1e6, 3))
        row = json.loads(p.stdout)
        calls.append(round(row["ns"] / 1e6, 3))
    print(json.dumps({
        "node": row["version"],
        "platform": "Ubuntu WSL x86_64",
        "runs": len(calls),
        "calls_per_run": 100000,
        "host_and_batch_ms": elapsed,
        "batch_ms": calls,
        "host_and_batch_median_ms": round(statistics.median(elapsed), 4),
        "batch_median_ms": round(statistics.median(calls), 4)
    },indent=2))
