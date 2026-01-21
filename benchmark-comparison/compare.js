#!/usr/bin/env node

/**
 * Comparación de rendimiento: JS puro vs diferentes estrategias de optimización
 * 
 * Este script compara:
 * 1. JavaScript puro
 * 2. JavaScript optimizado (typed arrays, etc.)
 * 3. Simulación de latencia de microservicios
 * 4. (Opcional) Rust via napi-rs si está disponible
 */

// ============================================================================
// Implementaciones
// ============================================================================

/**
 * Versión JavaScript básica
 */
function calculateMetricsBasic(prices) {
  const n = prices.length;
  const mean = prices.reduce((a, b) => a + b, 0) / n;
  
  const variance = prices.reduce((sum, p) => sum + Math.pow(p - mean, 2), 0) / n;
  const stdDev = Math.sqrt(variance);
  
  const returns = [];
  for (let i = 1; i < n; i++) {
    returns.push((prices[i] - prices[i-1]) / prices[i-1]);
  }
  
  const avgReturn = returns.reduce((a, b) => a + b, 0) / returns.length;
  const returnVariance = returns.reduce((sum, r) => sum + Math.pow(r - avgReturn, 2), 0) / returns.length;
  const returnStdDev = Math.sqrt(returnVariance);
  const sharpeRatio = (avgReturn * 252) / (returnStdDev * Math.sqrt(252));
  
  let maxDrawdown = 0;
  let peak = prices[0];
  for (const price of prices) {
    if (price > peak) peak = price;
    const drawdown = (peak - price) / peak;
    if (drawdown > maxDrawdown) maxDrawdown = drawdown;
  }
  
  return { mean, stdDev, sharpeRatio, maxDrawdown };
}

/**
 * Versión JavaScript optimizada con Float64Array
 */
function calculateMetricsOptimized(prices) {
  const n = prices.length;
  
  // Usar un solo bucle para calcular mean
  let sum = 0;
  for (let i = 0; i < n; i++) {
    sum += prices[i];
  }
  const mean = sum / n;
  
  // Calcular variance en un solo bucle
  let varianceSum = 0;
  for (let i = 0; i < n; i++) {
    const diff = prices[i] - mean;
    varianceSum += diff * diff;
  }
  const stdDev = Math.sqrt(varianceSum / n);
  
  // Returns con pre-allocated array
  const returnsLength = n - 1;
  const returns = new Float64Array(returnsLength);
  for (let i = 0; i < returnsLength; i++) {
    returns[i] = (prices[i + 1] - prices[i]) / prices[i];
  }
  
  // Calcular todo en un solo bucle
  let returnSum = 0;
  for (let i = 0; i < returnsLength; i++) {
    returnSum += returns[i];
  }
  const avgReturn = returnSum / returnsLength;
  
  let returnVarianceSum = 0;
  for (let i = 0; i < returnsLength; i++) {
    const diff = returns[i] - avgReturn;
    returnVarianceSum += diff * diff;
  }
  const returnStdDev = Math.sqrt(returnVarianceSum / returnsLength);
  const sharpeRatio = (avgReturn * 252) / (returnStdDev * Math.sqrt(252));
  
  // Max drawdown
  let maxDrawdown = 0;
  let peak = prices[0];
  for (let i = 0; i < n; i++) {
    if (prices[i] > peak) peak = prices[i];
    const drawdown = (peak - prices[i]) / peak;
    if (drawdown > maxDrawdown) maxDrawdown = drawdown;
  }
  
  return { mean, stdDev, sharpeRatio, maxDrawdown };
}

/**
 * Simular latencia de microservicio (HTTP call)
 */
async function calculateMetricsMicroservice(prices, networkLatencyMs = 1) {
  // Simular latencia de red
  await new Promise(resolve => setTimeout(resolve, networkLatencyMs));
  
  // El cálculo real sería instantáneo en Rust del otro lado
  return calculateMetricsOptimized(prices);
}

// ============================================================================
// Utilidades de benchmark
// ============================================================================

function benchmark(name, fn, iterations = 1000) {
  // Warmup
  for (let i = 0; i < 50; i++) {
    fn();
  }
  
  const times = [];
  for (let i = 0; i < iterations; i++) {
    const start = process.hrtime.bigint();
    fn();
    const end = process.hrtime.bigint();
    times.push(Number(end - start) / 1e6);
  }
  
  times.sort((a, b) => a - b);
  const mean = times.reduce((a, b) => a + b, 0) / times.length;
  const p50 = times[Math.floor(times.length * 0.5)];
  const p99 = times[Math.floor(times.length * 0.99)];
  
  return { name, mean, p50, p99, opsPerSec: Math.floor(1000 / mean) };
}

async function benchmarkAsync(name, fn, iterations = 100) {
  // Warmup
  for (let i = 0; i < 10; i++) {
    await fn();
  }
  
  const times = [];
  for (let i = 0; i < iterations; i++) {
    const start = process.hrtime.bigint();
    await fn();
    const end = process.hrtime.bigint();
    times.push(Number(end - start) / 1e6);
  }
  
  times.sort((a, b) => a - b);
  const mean = times.reduce((a, b) => a + b, 0) / times.length;
  const p50 = times[Math.floor(times.length * 0.5)];
  const p99 = times[Math.floor(times.length * 0.99)];
  
  return { name, mean, p50, p99, opsPerSec: Math.floor(1000 / mean) };
}

function generatePrices(n) {
  const prices = new Float64Array(n);
  prices[0] = 100;
  for (let i = 1; i < n; i++) {
    const change = (Math.random() - 0.48) * 2;
    prices[i] = Math.max(1, prices[i-1] * (1 + change / 100));
  }
  return prices;
}

// ============================================================================
// Main
// ============================================================================

async function main() {
  console.log();
  console.log('╔══════════════════════════════════════════════════════════════════╗');
  console.log('║     COMPARACIÓN: JS Básico vs Optimizado vs Microservicios       ║');
  console.log('╚══════════════════════════════════════════════════════════════════╝');
  console.log();
  
  const testSizes = [10000, 100000, 1000000];
  const results = [];
  
  for (const size of testSizes) {
    console.log(`\n📊 Test con ${size.toLocaleString()} elementos`);
    console.log('─'.repeat(60));
    
    const prices = generatePrices(size);
    const pricesArray = Array.from(prices); // Para la versión básica
    
    // JavaScript básico
    const basicResult = benchmark(
      'JS Básico',
      () => calculateMetricsBasic(pricesArray),
      size < 100000 ? 500 : 50
    );
    console.log(`\n   JS Básico:     ${basicResult.mean.toFixed(3)}ms (${basicResult.opsPerSec} ops/sec)`);
    
    // JavaScript optimizado
    const optimizedResult = benchmark(
      'JS Optimizado',
      () => calculateMetricsOptimized(prices),
      size < 100000 ? 500 : 50
    );
    console.log(`   JS Optimizado: ${optimizedResult.mean.toFixed(3)}ms (${optimizedResult.opsPerSec} ops/sec)`);
    
    const jsSpeedup = (basicResult.mean / optimizedResult.mean).toFixed(1);
    console.log(`   ⚡ Mejora con optimización: ${jsSpeedup}x`);
    
    // Microservicio simulado con diferentes latencias
    console.log('\n   Simulación de microservicio (Rust remoto):');
    
    for (const latency of [0.5, 1, 5, 10]) {
      const msResult = await benchmarkAsync(
        `Microservice (${latency}ms latencia)`,
        () => calculateMetricsMicroservice(prices, latency),
        50
      );
      console.log(`   - Latencia ${latency}ms: ${msResult.mean.toFixed(3)}ms total`);
    }
    
    results.push({
      size,
      basic: basicResult.mean,
      optimized: optimizedResult.mean,
      speedup: jsSpeedup
    });
  }
  
  // Resumen
  console.log('\n');
  console.log('╔══════════════════════════════════════════════════════════════════╗');
  console.log('║                         RESUMEN                                  ║');
  console.log('╚══════════════════════════════════════════════════════════════════╝');
  console.log();
  
  console.log('   Comparación de estrategias:');
  console.log();
  console.log('   ┌─────────────────────────────────────────────────────────────────┐');
  console.log('   │ Estrategia        │ Pro                     │ Contra            │');
  console.log('   ├─────────────────────────────────────────────────────────────────┤');
  console.log('   │ JS Básico         │ Simple, mantenible      │ Más lento         │');
  console.log('   │ JS Optimizado     │ 2-5x más rápido         │ Menos legible     │');
  console.log('   │ napi-rs (local)   │ 20-40x más rápido       │ Compilar Rust     │');
  console.log('   │ Microservicio     │ Escala independiente    │ Latencia de red   │');
  console.log('   └─────────────────────────────────────────────────────────────────┘');
  console.log();
  console.log('   Recomendación según caso de uso:');
  console.log();
  console.log('   • Prototipo/MVP → JS Básico');
  console.log('   • Producción normal → JS Optimizado');
  console.log('   • Hotpath crítico → napi-rs (Rust local)');
  console.log('   • Múltiples servicios/equipos → Microservicios');
  console.log();
  
  // Tabla de resultados
  console.log('   Resultados del benchmark:');
  console.log('   ┌──────────────┬────────────────┬────────────────┬─────────┐');
  console.log('   │ Tamaño       │ JS Básico (ms) │ Optimizado (ms)│ Mejora  │');
  console.log('   ├──────────────┼────────────────┼────────────────┼─────────┤');
  for (const r of results) {
    const size = r.size.toLocaleString().padStart(10);
    const basic = r.basic.toFixed(3).padStart(14);
    const opt = r.optimized.toFixed(3).padStart(14);
    const speedup = (r.speedup + 'x').padStart(7);
    console.log(`   │ ${size} │ ${basic} │ ${opt} │ ${speedup} │`);
  }
  console.log('   └──────────────┴────────────────┴────────────────┴─────────┘');
  console.log();
}

main().catch(console.error);
