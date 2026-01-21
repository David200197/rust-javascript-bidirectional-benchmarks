
╔══════════════════════════════════════════════════════════════════╗
║          BENCHMARK: Rust executing JavaScript (deno_core)        ║
╚══════════════════════════════════════════════════════════════════╝

⏱️  Test 1: Runtime Initialization Time
────────────────────────────────────────────────────────────
   V8 Runtime Initialization:
   - Mean:  5.923 ms
   - Min:   5.349 ms
   - Max:   9.630 ms

📦 Test 2: JavaScript Code Execution
────────────────────────────────────────────────────────────

   Array size: 1000 elements
   JavaScript (via deno_core): 1.557 ms (642 ops/sec)
   Pure Rust:                  0.008 ms (118965 ops/sec)
   V8 Overhead:                185.2x

   Array size: 10000 elements
   JavaScript (via deno_core): 4.956 ms (202 ops/sec)
   Pure Rust:                  0.046 ms (21957 ops/sec)
   V8 Overhead:                108.8x

   Array size: 100000 elements
   JavaScript (via deno_core): 21.885 ms (46 ops/sec)
   Pure Rust:                  0.461 ms (2168 ops/sec)
   V8 Overhead:                47.5x

🔄 Test 3: JavaScript calling Rust operations (ops)
────────────────────────────────────────────────────────────

   1000 bidirectional calls per iteration:
   - Total time: 2.989 ms
   - Throughput: 334505 ops/sec

🔌 Test 4: Plugin System (business rules in JS)
────────────────────────────────────────────────────────────

   Payment plugin (500 transactions per batch):
   - Time per batch: 2.245 ms
   - Throughput: 222754 payments/sec

♻️  Test 5: Reused runtime vs new each time
────────────────────────────────────────────────────────────

   1000 executions of simple code:
   - New runtime each time:  6132.9 ms (163 ops/sec)
   - Reused runtime:         0.7 ms (1368972 ops/sec)
   - Speedup from reusing:   8395.8x

╔══════════════════════════════════════════════════════════════════╗
║                           SUMMARY                                ║
╚══════════════════════════════════════════════════════════════════╝

   ✅ deno_core allows executing JavaScript from Rust
   ✅ 'ops' allow calling Rust code from JavaScript
   ✅ V8 is very fast once initialized
   ✅ Reusing the runtime significantly improves performance

   Ideal use cases:
   - Dynamic plugin systems
   - Configurable business rules without recompiling
   - Scripting for advanced users
   - Runtime expression evaluation

