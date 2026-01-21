
╔══════════════════════════════════════════════════════════════════╗
║     BENCHMARK OPTIMIZADO: Rust + JavaScript (deno_core)          ║
╚══════════════════════════════════════════════════════════════════╝

⏱️  Test 1: Runtime Initialization Time
────────────────────────────────────────────────────────────
   V8 Runtime Initialization:
   - Mean:  5.732 ms
   - Min:   5.216 ms
   - Max:   10.607 ms

📦 Test 2: JavaScript Code Execution (OPTIMIZED)
────────────────────────────────────────────────────────────

   Array size: 1000 elements
   JS Optimizado (runtime reutilizado): 0.033 ms (30106 ops/sec)
   Rust puro:                           0.004 ms (278963 ops/sec)
   V8 Overhead:                         9.3x

   Array size: 10000 elements
   JS Optimizado (runtime reutilizado): 0.208 ms (4811 ops/sec)
   Rust puro:                           0.036 ms (28002 ops/sec)
   V8 Overhead:                         5.8x

   Array size: 100000 elements
   JS Optimizado (runtime reutilizado): 2.329 ms (429 ops/sec)
   Rust puro:                           0.354 ms (2822 ops/sec)
   V8 Overhead:                         6.6x

🔄 Test 3: Operaciones bidireccionales (OPTIMIZADO con batch)
────────────────────────────────────────────────────────────

   1000 usuarios procesados:
   - Llamadas individuales: 1.155 ms (865730 ops/sec)
   - Llamada batch:         1.289 ms (775626 ops/sec)
   - Mejora batch:          0.9x

🔌 Test 4: Sistema de plugins (COMPARACIÓN: JS vs Rust)
────────────────────────────────────────────────────────────

   Plugin de pagos (500 transacciones por batch):
   - Lógica en JS:   0.647 ms (773021 pagos/sec)
   - Lógica en Rust: 0.455 ms (1098547 pagos/sec)
   - Mejora Rust:    1.4x

♻️  Test 5: Impacto de reutilizar runtime
────────────────────────────────────────────────────────────

   1000 ejecuciones de código simple:
   - Runtime nuevo cada vez:  6168.5 ms (162 ops/sec)
   - Runtime reutilizado:     0.8 ms (1316595 ops/sec)
   - Mejora por reutilizar:   8121.4x

╔══════════════════════════════════════════════════════════════════╗
║                    RESUMEN DE OPTIMIZACIONES                     ║
╚══════════════════════════════════════════════════════════════════╝

   🎯 Optimizaciones aplicadas:
   1. Reutilización del runtime V8 (evita init de ~6ms)
   2. Código JS optimizado (bucles simples, Float64Array)
   3. Procesamiento batch (reduce cruces JS<->Rust)
   4. Lógica pesada movida a Rust (op_rust_process_payments)

   📊 Mejores prácticas:
   - SIEMPRE reutilizar el runtime V8
   - Usar operaciones batch para múltiples items
   - Mover cálculos pesados a Rust ops
   - JS solo para orquestación y lógica ligera

