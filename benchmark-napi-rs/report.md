
> benchmark-napi-rs@1.0.0 benchmark
> node src/benchmark.js


╔══════════════════════════════════════════════════════════════════╗
║           BENCHMARK: JavaScript vs Rust (napi-rs)                ║
╚══════════════════════════════════════════════════════════════════╝

📊 Test 1: Financial Metrics
────────────────────────────────────────────────────────────

   Array size: 10,000 elements
   JavaScript: 0.4769ms (2096 ops/sec)
   Rust:       0.5243ms (1907 ops/sec)
   ⚡ Speedup: 0.9x

   Array size: 100,000 elements
   JavaScript: 15.2698ms (65 ops/sec)
   Rust:       6.6652ms (150 ops/sec)
   ⚡ Speedup: 2.3x

   Array size: 1,000,000 elements
   JavaScript: 173.8507ms (5 ops/sec)
   Rust:       70.4628ms (14 ops/sec)
   ⚡ Speedup: 2.5x


🔢 Test 2: Fibonacci
────────────────────────────────────────────────────────────

   Fibonacci(40)
   JavaScript: 0.0006ms
   Rust:       0.0001ms
   ⚡ Speedup: 6.0x

   Fibonacci(50)
   JavaScript: 0.0004ms
   Rust:       0.0001ms
   ⚡ Speedup: 4.0x

   Fibonacci(70)
   JavaScript: 0.0005ms
   Rust:       0.0001ms
   ⚡ Speedup: 5.0x

   Fibonacci(90)
   JavaScript: 0.0006ms
   Rust:       0.0001ms
   ⚡ Speedup: 6.0x


📈 Test 3: Array Sorting
────────────────────────────────────────────────────────────

   Array size: 10,000 elements
   JavaScript: 2.4421ms
   Rust:       1.8133ms
   ⚡ Speedup: 1.3x

   Array size: 100,000 elements
   JavaScript: 38.8739ms
   Rust:       21.0795ms
   ⚡ Speedup: 1.8x

   Array size: 500,000 elements
   JavaScript: 253.1159ms
   Rust:       104.6107ms
   ⚡ Speedup: 2.4x


🔍 Test 4: Count Primes (Sieve of Eratosthenes)
────────────────────────────────────────────────────────────

   Primes up to: 100,000
   JavaScript: 1.7364ms
   Rust:       0.1975ms
   ⚡ Speedup: 8.8x

   Primes up to: 1,000,000
   JavaScript: 19.3579ms
   Rust:       2.2035ms
   ⚡ Speedup: 8.8x

   Primes up to: 10,000,000
   JavaScript: 250.4806ms
   Rust:       27.1144ms
   ⚡ Speedup: 9.2x


🔐 Test 5: String Hashing
────────────────────────────────────────────────────────────

   String length: 1,000 characters
   JavaScript: 0.0714ms
   Rust:       0.0014ms
   ⚡ Speedup: 51.0x

   String length: 10,000 characters
   JavaScript: 0.7609ms
   Rust:       0.0116ms
   ⚡ Speedup: 65.6x

   String length: 100,000 characters
   JavaScript: 7.4649ms
   Rust:       0.1136ms
   ⚡ Speedup: 65.7x


╔══════════════════════════════════════════════════════════════════╗
║                           SUMMARY                                ║
╚══════════════════════════════════════════════════════════════════╝

┌────────────────────┬──────────────┬──────────┬──────────┬─────────┐
│ Test               │ Size         │ JS (ms)  │ Rust (ms)│ Speedup │
├────────────────────┼──────────────┼──────────┼──────────┼─────────┤
│ Financial Metrics  │       10,000 │   0.4769 │   0.5243 │    0.9x │
│ Financial Metrics  │      100,000 │  15.2698 │   6.6652 │    2.3x │
│ Financial Metrics  │    1,000,000 │ 173.8507 │  70.4628 │    2.5x │
│ Fibonacci          │           40 │   0.0006 │   0.0001 │    6.0x │
│ Fibonacci          │           50 │   0.0004 │   0.0001 │    4.0x │
│ Fibonacci          │           70 │   0.0005 │   0.0001 │    5.0x │
│ Fibonacci          │           90 │   0.0006 │   0.0001 │    6.0x │
│ Sort               │       10,000 │   2.4421 │   1.8133 │    1.3x │
│ Sort               │      100,000 │  38.8739 │  21.0795 │    1.8x │
│ Sort               │      500,000 │ 253.1159 │ 104.6107 │    2.4x │
│ Count Primes       │      100,000 │   1.7364 │   0.1975 │    8.8x │
│ Count Primes       │    1,000,000 │  19.3579 │   2.2035 │    8.8x │
│ Count Primes       │   10,000,000 │ 250.4806 │  27.1144 │    9.2x │
│ String Hash        │        1,000 │   0.0714 │   0.0014 │   51.0x │
│ String Hash        │       10,000 │   0.7609 │   0.0116 │   65.6x │
│ String Hash        │      100,000 │   7.4649 │   0.1136 │   65.7x │
└────────────────────┴──────────────┴──────────┴──────────┴─────────┘

   📈 Average speedup: 15.1x


