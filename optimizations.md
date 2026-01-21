# Benchmarks Optimizados - Rust + JavaScript

## Optimizaciones Aplicadas

### 1. benchmark-rustyscript (deno_core) - Rust ejecutando JS

#### Problema Original
- V8 Overhead: **47x - 185x** vs Rust puro
- Se creaba un nuevo runtime para cada iteración del benchmark
- El código JS usaba `reduce()` y `Math.pow()` (lentos)
- No se exponían operaciones de Rust para cálculos pesados

#### Optimizaciones Aplicadas

| Optimización | Impacto Esperado |
|--------------|------------------|
| **Reutilizar runtime V8** | ~8,000x mejora |
| **Código JS optimizado** (bucles simples, Float64Array) | 2-5x mejora |
| **Exponer `op_rust_calculate_metrics`** | Elimina overhead V8 |
| **Operaciones batch** (`op_rust_batch_query_users`) | Reduce cruces JS↔Rust |
| **Procesar todo en Rust** (`op_rust_process_payments`) | Máximo rendimiento |
| **Warmup antes de benchmark** | Mediciones más precisas |

#### Nuevas Operaciones de Rust
```rust
// Cálculo de métricas completamente en Rust
op_rust_calculate_metrics(prices: Vec<f64>) -> FinancialMetrics

// Batch query de usuarios (reduce cruces)
op_rust_batch_query_users(user_ids: Vec<i32>) -> Vec<User>

// Procesamiento completo de pagos en Rust
op_rust_process_payments(requests: Vec<PaymentRequest>) -> Vec<PaymentResult>
```

---

### 2. benchmark-napi-rs (JS → Rust)

#### Problema Original
- Speedup promedio: **14.5x**
- No usaba paralelización para datasets grandes
- Algoritmos no optimizados (múltiples pasadas)

#### Optimizaciones Aplicadas

| Optimización | Impacto Esperado |
|--------------|------------------|
| **Rayon (paralelización)** | 2-4x para arrays >50K |
| **Single-pass algorithms** | 10-20% mejora |
| **Constantes pre-computadas** | Micro-optimización |
| **Loop unrolling en hash** | 30-50% mejora |
| **Parallel sort** para arrays grandes | 2-3x mejora |
| **Parallel count** para primos | 2-4x mejora |
| **Batch operations** | Reduce overhead JS↔Rust |

#### Mejoras en Algoritmos

**Financial Metrics - Antes:**
```rust
// Múltiples pasadas sobre los datos
let mean = prices.iter().sum::<f64>() / n;
let variance = prices.iter().map(|p| (p - mean).powi(2)).sum::<f64>() / n;
// ... más pasadas
```

**Financial Metrics - Después:**
```rust
// Primera pasada: mean + max_drawdown combinados
for &price in prices {
    sum += price;
    if price > peak { peak = price; }
    // max_drawdown calculation
}

// Segunda pasada: variance + returns combinados
// Paralelización automática para n > 50,000
```

**String Hash - Antes:**
```rust
for c in input.bytes() {
    hash = ((hash << 5).wrapping_add(hash)).wrapping_add(c as u64);
}
```

**String Hash - Después:**
```rust
// Loop unrolling - procesa 4 bytes por iteración
for chunk in bytes.chunks_exact(4) {
    hash = ((hash << 5).wrapping_add(hash)).wrapping_add(chunk[0] as u64);
    hash = ((hash << 5).wrapping_add(hash)).wrapping_add(chunk[1] as u64);
    hash = ((hash << 5).wrapping_add(hash)).wrapping_add(chunk[2] as u64);
    hash = ((hash << 5).wrapping_add(hash)).wrapping_add(chunk[3] as u64);
}
```

---

## Mejoras Esperadas

### deno_core (antes → después)

| Test | Antes | Esperado |
|------|-------|----------|
| V8 Overhead (1K) | 185x | **<10x** |
| V8 Overhead (100K) | 47x | **<5x** |
| Plugin throughput | 222K/sec | **>500K/sec** |
| Ops bidireccionales | 334K/sec | **>1M/sec** |

### napi-rs (antes → después)

| Test | Antes | Esperado |
|------|-------|----------|
| Financial Metrics (1M) | 2.4x | **4-5x** |
| String Hash | 80x | **100x+** |
| Count Primes | 8x | **12-15x** |
| Sort (500K) | 2.3x | **4-5x** |
| **Promedio** | 14.5x | **>25x** |

---

## Cómo Ejecutar

### deno_core
```bash
cd benchmark-rustyscript
cargo run --release
```

### napi-rs
```bash
cd benchmark-napi-rs
npm install
cd native && npm run build && cd ..
npm run benchmark
```

---

## Principios de Optimización

1. **Reutilizar siempre el runtime V8** - La inicialización cuesta ~6ms
2. **Mover cálculos pesados a Rust** - Exponer como operaciones
3. **Usar operaciones batch** - Reduce cruces de frontera JS↔Rust
4. **Paralelizar para datasets grandes** - Rayon para >50K elementos
5. **Evitar allocations innecesarias** - Pre-allocar vectores
6. **Single-pass algorithms** - Combinar operaciones cuando sea posible
7. **Constantes pre-computadas** - sqrt(252) = 15.874507866387544
