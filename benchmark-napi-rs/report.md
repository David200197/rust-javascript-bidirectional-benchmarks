
> benchmark-napi-rs@1.0.0 benchmark
> node src/benchmark.js


╔══════════════════════════════════════════════════════════════════╗
║           BENCHMARK: JavaScript vs Rust (napi-rs)                ║
╚══════════════════════════════════════════════════════════════════╝

📊 Test 1: Financial Metrics
────────────────────────────────────────────────────────────

   Array size: 10,000 elements
   JavaScript: 0.7581ms (1319 ops/sec)
   Rust:       0.5156ms (1939 ops/sec)
   ⚡ Speedup: 1.5x

   Array size: 100,000 elements
   JavaScript: 14.9541ms (66 ops/sec)
   Rust:       6.8368ms (146 ops/sec)
   ⚡ Speedup: 2.2x

   Array size: 1,000,000 elements
   JavaScript: 174.2938ms (5 ops/sec)
   Rust:       71.2261ms (14 ops/sec)
   ⚡ Speedup: 2.4x


🔢 Test 2: Fibonacci
────────────────────────────────────────────────────────────

   Fibonacci(40)
   JavaScript: 0.0004ms
   Rust:       0.0003ms
   ⚡ Speedup: 1.3x

   Fibonacci(50)
   JavaScript: 0.0005ms
   Rust:       0.0001ms
   ⚡ Speedup: 5.0x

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
   JavaScript: 2.6559ms
   Rust:       1.8380ms
   ⚡ Speedup: 1.4x

   Array size: 100,000 elements
   JavaScript: 37.9232ms
   Rust:       20.7568ms
   ⚡ Speedup: 1.8x

   Array size: 500,000 elements
   JavaScript: 240.4996ms
   Rust:       103.7615ms
   ⚡ Speedup: 2.3x


🔍 Test 4: Count Primes (Sieve of Eratosthenes)
────────────────────────────────────────────────────────────

   Primes up to: 100,000
   JavaScript: 1.5486ms
   Rust:       0.1964ms
   ⚡ Speedup: 7.9x

   Primes up to: 1,000,000
   JavaScript: 18.6625ms
   Rust:       2.2714ms
   ⚡ Speedup: 8.2x

   Primes up to: 10,000,000
   JavaScript: 298.5383ms
   Rust:       38.3465ms
   ⚡ Speedup: 7.8x


🔐 Test 5: String Hashing
────────────────────────────────────────────────────────────

   String length: 1,000 characters
   JavaScript: 0.0746ms
   Rust:       0.0022ms
   ⚡ Speedup: 33.9x

   String length: 10,000 characters
   JavaScript: 0.7606ms
   Rust:       0.0116ms
   ⚡ Speedup: 65.6x

   String length: 100,000 characters
   JavaScript: 9.1301ms
   Rust:       0.1143ms
   ⚡ Speedup: 79.9x


╔══════════════════════════════════════════════════════════════════╗
║                           SUMMARY                                ║
╚══════════════════════════════════════════════════════════════════╝

┌────────────────────┬──────────────┬──────────┬──────────┬─────────┐
│ Test               │ Size         │ JS (ms)  │ Rust (ms)│ Speedup │
├────────────────────┼──────────────┼──────────┼──────────┼─────────┤
│ Financial Metrics  │       10,000 │   0.7581 │   0.5156 │    1.5x │
│ Financial Metrics  │      100,000 │  14.9541 │   6.8368 │    2.2x │
│ Financial Metrics  │    1,000,000 │ 174.2938 │  71.2261 │    2.4x │
│ Fibonacci          │           40 │   0.0004 │   0.0003 │    1.3x │
│ Fibonacci          │           50 │   0.0005 │   0.0001 │    5.0x │
│ Fibonacci          │           70 │   0.0005 │   0.0001 │    5.0x │
│ Fibonacci          │           90 │   0.0006 │   0.0001 │    6.0x │
│ Sort               │       10,000 │   2.6559 │   1.8380 │    1.4x │
│ Sort               │      100,000 │  37.9232 │  20.7568 │    1.8x │
│ Sort               │      500,000 │ 240.4996 │ 103.7615 │    2.3x │
│ Count Primes       │      100,000 │   1.5486 │   0.1964 │    7.9x │
│ Count Primes       │    1,000,000 │  18.6625 │   2.2714 │    8.2x │
│ Count Primes       │   10,000,000 │ 298.5383 │  38.3465 │    7.8x │
│ String Hash        │        1,000 │   0.0746 │   0.0022 │   33.9x │
│ String Hash        │       10,000 │   0.7606 │   0.0116 │   65.6x │
│ String Hash        │      100,000 │   9.1301 │   0.1143 │   79.9x │
└────────────────────┴──────────────┴──────────┴──────────┴─────────┘

   📈 Average speedup: 14.5x


