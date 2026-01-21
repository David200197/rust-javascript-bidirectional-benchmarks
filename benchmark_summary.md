# Executive Summary: Rust + JavaScript Benchmarks

## 📊 Key Results

### 1. Pure JavaScript Optimization (benchmark-comparison)

| Array Size | Basic JS | Optimized JS | Improvement |
|------------|----------|--------------|-------------|
| 10,000     | 0.121ms  | 0.121ms      | 1.0x        |
| 100,000    | 3.155ms  | 1.424ms      | **2.2x**    |
| 1,000,000  | 34.03ms  | 6.506ms      | **5.2x**    |

**Conclusion:** Optimizing JS (Float64Array, simple loops) yields up to **5x improvement** without touching Rust.

---

### 2. napi-rs: JavaScript Calling Rust (benchmark-napi-rs)

| Operation | Average Improvement | Best Case |
|-----------|---------------------|-----------|
| String Hashing | **51-66x** | 65.7x |
| Count Primes | **8.8-9.2x** | 9.2x |
| Fibonacci | **4-6x** | 6.0x |
| Financial Metrics | **0.9-2.5x** | 2.5x |
| Sorting | **1.3-2.4x** | 2.4x |

**Average Speedup: 15.1x**

**Conclusion:** Rust excels at **CPU-bound** operations (hashing: 66x, primes: 9x). For **memory-bound** operations (sorting, financial metrics), improvement is modest (2-3x).

---

### 3. deno_core: Rust Executing JavaScript (benchmark-rustyscript)

| Metric | Value |
|--------|-------|
| V8 Initialization | **5.7ms** average |
| V8 Overhead (1K elements) | 9.3x vs pure Rust |
| V8 Overhead (100K elements) | 6.6x vs pure Rust |
| **Runtime reuse improvement** | **8,121x** |
| Plugin JS vs Rust | Rust **1.4x** faster |
| Payment throughput (Rust) | **1.1M payments/sec** |

**Conclusion:** Reusing the V8 runtime is **critical** - the difference between 162 ops/sec and 1.3M ops/sec.

---

## 🎯 Main Findings

### ✅ What DOES Work

| Technique | Impact | When to use |
|-----------|--------|-------------|
| Reuse V8 runtime | **8,121x** | ALWAYS in deno_core |
| String hashing in Rust | **66x** | Any hashing operation |
| Prime counting in Rust | **9x** | Mathematical algorithms |
| Optimize JS first | **5x** | Before integrating Rust |
| Move heavy logic to Rust ops | **1.4x** | Compute-heavy plugins |

### ❌ What DOESN'T Work as Expected

| Technique | Result | Why |
|-----------|--------|-----|
| Batch vs Individual (fast ops) | **0.9x** (worse) | Array serialization exceeds benefit |
| Rust for small arrays (10K) | **0.9x** | FFI overhead dominates |
| Microservices for performance | **-10x** | Network latency (5-10ms) dominates |

---

## 📈 Visual Comparison

```
Performance improvement by technique:

Reuse V8 runtime          ████████████████████████████████████████ 8121x
String hash (Rust)        ██████████████████████████ 66x  
Primes (Rust)             ████████ 9x
Optimize JS               █████ 5x
Financial metrics (Rust)  ██ 2.5x
Sorting (Rust)            ██ 2.4x
Plugin Rust vs JS         █ 1.4x
Batch ops                 ▌ 0.9x (worse)
```

---

## 🏆 Recommendations by Use Case

| Scenario | Recommended Strategy | Expected Improvement |
|----------|---------------------|----------------------|
| **Prototype/MVP** | Basic JavaScript | Baseline |
| **General production** | Optimized JS | **5x** |
| **Intensive hashing** | Rust via napi-rs | **66x** |
| **Mathematical calculations** | Rust via napi-rs | **9x** |
| **Plugin system** | deno_core + reused runtime | **8,000x** vs creating new |
| **Financial processing** | Rust for datasets >100K | **2.5x** |
| **Multi-team/scaling** | Microservices | (accept latency) |

---

## ⚠️ Common Mistakes to Avoid

1. **Creating new V8 runtime per operation** → 8,000x slower
2. **Using Rust for small arrays (<10K)** → No benefit or worse
3. **Expecting improvements on memory-bound operations** → Maximum 2-3x
4. **Using batch with `#[op2(fast)]` operations** → Serialization kills performance
5. **Microservices for latency-critical paths** → Network adds 5-10ms minimum

---

## 📋 Optimization Checklist

```
□ Is the JS code optimized? (loops, typed arrays)
□ Am I reusing the V8 runtime?
□ Is the operation CPU-bound? → Consider Rust
□ Is the dataset >50K elements? → Rust is worth it
□ Is it hashing or math? → Rust definitely
□ Is it sorting or memory-bound? → Probably not worth it
□ Do I need latency <1ms? → Avoid microservices
```

---

## 🔑 Final Conclusion

**The golden rule:** 

1. **Optimize JS first** → 5x free without complexity
2. **Reuse the V8 runtime** → 8,000x difference
3. **Rust for specific operations** → Hashing (66x), math (9x)
4. **Don't over-engineer** → 2x improvement rarely justifies Rust complexity

**Average napi-rs speedup: 15.1x** - but the real value is in specific cases where Rust shines (hashing: 66x, primes: 9x).