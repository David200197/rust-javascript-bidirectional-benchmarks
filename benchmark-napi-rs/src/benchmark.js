#!/usr/bin/env node

/**
 * Benchmark: JavaScript vs Rust (napi-rs)
 * 
 * Compara el rendimiento de funciones idénticas implementadas
 * en JavaScript puro vs Rust (via napi-rs)
 */

const path = require('path');
const jsImpl = require('./js-implementations');

// Intentar cargar el addon nativo
let rustImpl;
try {
  rustImpl = require('../native/financial-metrics.linux-x64-gnu.node');
} catch (e1) {
  try {
    rustImpl = require('../native/financial-metrics.darwin-arm64.node');
  } catch (e2) {
    try {
      rustImpl = require('../native/financial-metrics.darwin-x64.node');
    } catch (e3) {
      try {
        rustImpl = require('../native/financial-metrics.win32-x64-msvc.node');
      } catch (e4) {
        console.error('❌ No se pudo cargar el addon nativo de Rust.');
        console.error('   Ejecuta primero: cd native && npm run build');
        console.error('');
        console.error('   Continuando solo con benchmarks de JavaScript...');
        rustImpl = null;
      }
    }
  }
}

// ============================================================================
// Utilidades de benchmark
// ============================================================================

/**
 * Ejecuta una función múltiples veces y mide el tiempo
 */
function benchmark(name, fn, iterations = 1000) {
  // Warmup
  for (let i = 0; i < Math.min(100, iterations / 10); i++) {
    fn();
  }
  
  // Medición
  const times = [];
  for (let i = 0; i < iterations; i++) {
    const start = process.hrtime.bigint();
    fn();
    const end = process.hrtime.bigint();
    times.push(Number(end - start) / 1e6); // Convertir a ms
  }
  
  // Estadísticas
  times.sort((a, b) => a - b);
  const sum = times.reduce((a, b) => a + b, 0);
  const mean = sum / times.length;
  const median = times[Math.floor(times.length / 2)];
  const p99 = times[Math.floor(times.length * 0.99)];
  const min = times[0];
  const max = times[times.length - 1];
  
  return {
    name,
    iterations,
    mean: mean.toFixed(4),
    median: median.toFixed(4),
    min: min.toFixed(4),
    max: max.toFixed(4),
    p99: p99.toFixed(4),
    opsPerSec: Math.floor(1000 / mean)
  };
}

/**
 * Genera datos de prueba
 */
function generatePrices(n) {
  const prices = [100];
  for (let i = 1; i < n; i++) {
    // Random walk con drift
    const change = (Math.random() - 0.48) * 2;
    prices.push(Math.max(1, prices[i-1] * (1 + change / 100)));
  }
  return prices;
}

function generateRandomArray(n) {
  return Array.from({ length: n }, () => Math.random() * 1000);
}

function generateDataBatch(n) {
  return Array.from({ length: n }, (_, i) => ({
    id: i,
    value: Math.random() * 1000,
    name: `item_${i}`
  }));
}

// ============================================================================
// Benchmarks
// ============================================================================

function runBenchmarks(quick = false) {
  const results = [];
  const iterations = quick ? 100 : 1000;
  
  console.log('');
  console.log('╔══════════════════════════════════════════════════════════════════╗');
  console.log('║           BENCHMARK: JavaScript vs Rust (napi-rs)                ║');
  console.log('╚══════════════════════════════════════════════════════════════════╝');
  console.log('');
  
  // --------------------------------------------------------------------------
  // Test 1: Métricas financieras
  // --------------------------------------------------------------------------
  console.log('📊 Test 1: Métricas Financieras');
  console.log('─'.repeat(60));
  
  const testSizes = quick ? [10000, 100000] : [10000, 100000, 1000000];
  
  for (const size of testSizes) {
    const prices = generatePrices(size);
    console.log(`\n   Array size: ${size.toLocaleString()} elementos`);
    
    const jsResult = benchmark(
      `JS (n=${size})`,
      () => jsImpl.calculateFinancialMetrics(prices),
      iterations
    );
    console.log(`   JavaScript: ${jsResult.mean}ms (${jsResult.opsPerSec} ops/sec)`);
    
    if (rustImpl) {
      const rustResult = benchmark(
        `Rust (n=${size})`,
        () => rustImpl.calculateFinancialMetrics(prices),
        iterations
      );
      console.log(`   Rust:       ${rustResult.mean}ms (${rustResult.opsPerSec} ops/sec)`);
      
      const speedup = (parseFloat(jsResult.mean) / parseFloat(rustResult.mean)).toFixed(1);
      console.log(`   ⚡ Speedup: ${speedup}x`);
      
      results.push({
        test: 'Financial Metrics',
        size,
        js_ms: jsResult.mean,
        rust_ms: rustResult.mean,
        speedup
      });
    }
  }
  
  // --------------------------------------------------------------------------
  // Test 2: Fibonacci
  // --------------------------------------------------------------------------
  console.log('\n\n🔢 Test 2: Fibonacci');
  console.log('─'.repeat(60));
  
  const fibValues = quick ? [40, 50] : [40, 50, 70, 90];
  
  for (const n of fibValues) {
    console.log(`\n   Fibonacci(${n})`);
    
    const jsResult = benchmark(
      `JS fib(${n})`,
      () => jsImpl.fibonacci(n),
      iterations
    );
    console.log(`   JavaScript: ${jsResult.mean}ms`);
    
    if (rustImpl) {
      const rustResult = benchmark(
        `Rust fib(${n})`,
        () => rustImpl.fibonacci(n),
        iterations
      );
      console.log(`   Rust:       ${rustResult.mean}ms`);
      
      const speedup = (parseFloat(jsResult.mean) / parseFloat(rustResult.mean)).toFixed(1);
      console.log(`   ⚡ Speedup: ${speedup}x`);
      
      results.push({
        test: 'Fibonacci',
        size: n,
        js_ms: jsResult.mean,
        rust_ms: rustResult.mean,
        speedup
      });
    }
  }
  
  // --------------------------------------------------------------------------
  // Test 3: Ordenamiento
  // --------------------------------------------------------------------------
  console.log('\n\n📈 Test 3: Ordenamiento de Arrays');
  console.log('─'.repeat(60));
  
  const sortSizes = quick ? [10000, 100000] : [10000, 100000, 500000];
  
  for (const size of sortSizes) {
    console.log(`\n   Array size: ${size.toLocaleString()} elementos`);
    
    // Generar nuevo array para cada iteración (evitar cache de arrays ordenados)
    const jsResult = benchmark(
      `JS sort(${size})`,
      () => jsImpl.sortNumbers(generateRandomArray(size)),
      Math.floor(iterations / 10) // Menos iteraciones para sort
    );
    console.log(`   JavaScript: ${jsResult.mean}ms`);
    
    if (rustImpl) {
      const rustResult = benchmark(
        `Rust sort(${size})`,
        () => rustImpl.sortNumbers(generateRandomArray(size)),
        Math.floor(iterations / 10)
      );
      console.log(`   Rust:       ${rustResult.mean}ms`);
      
      const speedup = (parseFloat(jsResult.mean) / parseFloat(rustResult.mean)).toFixed(1);
      console.log(`   ⚡ Speedup: ${speedup}x`);
      
      results.push({
        test: 'Sort',
        size,
        js_ms: jsResult.mean,
        rust_ms: rustResult.mean,
        speedup
      });
    }
  }
  
  // --------------------------------------------------------------------------
  // Test 4: Números primos (CPU intensivo)
  // --------------------------------------------------------------------------
  console.log('\n\n🔍 Test 4: Contar Primos (Criba de Eratóstenes)');
  console.log('─'.repeat(60));
  
  const primeLimits = quick ? [100000, 1000000] : [100000, 1000000, 10000000];
  
  for (const n of primeLimits) {
    console.log(`\n   Primos hasta: ${n.toLocaleString()}`);
    
    const jsResult = benchmark(
      `JS primes(${n})`,
      () => jsImpl.countPrimes(n),
      Math.floor(iterations / 20)
    );
    console.log(`   JavaScript: ${jsResult.mean}ms`);
    
    if (rustImpl) {
      const rustResult = benchmark(
        `Rust primes(${n})`,
        () => rustImpl.countPrimes(n),
        Math.floor(iterations / 20)
      );
      console.log(`   Rust:       ${rustResult.mean}ms`);
      
      const speedup = (parseFloat(jsResult.mean) / parseFloat(rustResult.mean)).toFixed(1);
      console.log(`   ⚡ Speedup: ${speedup}x`);
      
      results.push({
        test: 'Count Primes',
        size: n,
        js_ms: jsResult.mean,
        rust_ms: rustResult.mean,
        speedup
      });
    }
  }
  
  // --------------------------------------------------------------------------
  // Test 5: Hash de strings
  // --------------------------------------------------------------------------
  console.log('\n\n🔐 Test 5: Hash de Strings');
  console.log('─'.repeat(60));
  
  const stringSizes = quick ? [1000, 10000] : [1000, 10000, 100000];
  
  for (const size of stringSizes) {
    const testString = 'a'.repeat(size);
    console.log(`\n   String length: ${size.toLocaleString()} caracteres`);
    
    const jsResult = benchmark(
      `JS hash(${size})`,
      () => jsImpl.hashString(testString),
      iterations
    );
    console.log(`   JavaScript: ${jsResult.mean}ms`);
    
    if (rustImpl) {
      const rustResult = benchmark(
        `Rust hash(${size})`,
        () => rustImpl.hashString(testString),
        iterations
      );
      console.log(`   Rust:       ${rustResult.mean}ms`);
      
      const speedup = (parseFloat(jsResult.mean) / parseFloat(rustResult.mean)).toFixed(1);
      console.log(`   ⚡ Speedup: ${speedup}x`);
      
      results.push({
        test: 'String Hash',
        size,
        js_ms: jsResult.mean,
        rust_ms: rustResult.mean,
        speedup
      });
    }
  }
  
  // --------------------------------------------------------------------------
  // Resumen
  // --------------------------------------------------------------------------
  console.log('\n');
  console.log('╔══════════════════════════════════════════════════════════════════╗');
  console.log('║                         RESUMEN                                  ║');
  console.log('╚══════════════════════════════════════════════════════════════════╝');
  
  if (results.length > 0) {
    console.log('\n┌────────────────────┬──────────────┬──────────┬──────────┬─────────┐');
    console.log('│ Test               │ Size         │ JS (ms)  │ Rust (ms)│ Speedup │');
    console.log('├────────────────────┼──────────────┼──────────┼──────────┼─────────┤');
    
    for (const r of results) {
      const test = r.test.padEnd(18);
      const size = r.size.toLocaleString().padStart(12);
      const js = r.js_ms.padStart(8);
      const rust = r.rust_ms.padStart(8);
      const speedup = (r.speedup + 'x').padStart(7);
      console.log(`│ ${test} │ ${size} │ ${js} │ ${rust} │ ${speedup} │`);
    }
    
    console.log('└────────────────────┴──────────────┴──────────┴──────────┴─────────┘');
    
    const avgSpeedup = (results.reduce((sum, r) => sum + parseFloat(r.speedup), 0) / results.length).toFixed(1);
    console.log(`\n   📈 Speedup promedio: ${avgSpeedup}x`);
  } else {
    console.log('\n   ⚠️  No se ejecutaron comparaciones con Rust.');
    console.log('   Para ver las comparaciones, compila el addon nativo:');
    console.log('   cd native && npm install && npm run build');
  }
  
  console.log('\n');
}

// ============================================================================
// Main
// ============================================================================

const quick = process.argv.includes('--quick');
runBenchmarks(quick);
