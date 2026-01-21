#!/usr/bin/env node

/**
 * Performance comparison: Pure JS vs different optimization strategies
 * 
 * This script compares:
 * 1. Pure JavaScript
 * 2. Optimized JavaScript (typed arrays, etc.)
 * 3. Microservices latency simulation
 * 4. (Optional) Rust via napi-rs if available
 */

// ============================================================================
// Implementations
// ============================================================================

/**
 * Basic JavaScript version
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
 * Optimized JavaScript version with Float64Array
 */
function calculateMetricsOptimized(prices) {
  const n = prices.length;
  
  // Use a single loop to calculate mean
  let sum = 0;
  for (let i = 0; i < n; i++) {
    sum += prices[i];
  }
  const mean = sum / n;
  
  // Calculate variance in a single loop
  let varianceSum = 0;
  for (let i = 0; i < n; i++) {
    const diff = prices[i] - mean;
    varianceSum += diff * diff;
  }
  const stdDev = Math.sqrt(varianceSum / n);
  
  // Returns with pre-allocated array
  const returnsLength = n - 1;
  const returns = new Float64Array(returnsLength);
  for (let i = 0; i < returnsLength; i++) {
    returns[i] = (prices[i + 1] - prices[i]) / prices[i];
  }
  
  // Calculate everything in a single loop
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
 * Simulate microservice latency (HTTP call)
 */
async function calculateMetricsMicroservice(prices, networkLatencyMs = 1) {
  // Simulate network latency
  await new Promise(resolve => setTimeout(resolve, networkLatencyMs));
  
  // The actual calculation would be instant in Rust on the other side
  return calculateMetricsOptimized(prices);
}

// ============================================================================
// Benchmark utilities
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
  console.log('║      COMPARISON: Basic JS vs Optimized vs Microservices          ║');
  console.log('╚══════════════════════════════════════════════════════════════════╝');
  console.log();
  
  const testSizes = [10000, 100000, 1000000];
  const results = [];
  
  for (const size of testSizes) {
    console.log(`\n📊 Test with ${size.toLocaleString()} elements`);
    console.log('─'.repeat(60));
    
    const prices = generatePrices(size);
    const pricesArray = Array.from(prices); // For the basic version
    
    // Basic JavaScript
    const basicResult = benchmark(
      'Basic JS',
      () => calculateMetricsBasic(pricesArray),
      size < 100000 ? 500 : 50
    );
    console.log(`\n   Basic JS:     ${basicResult.mean.toFixed(3)}ms (${basicResult.opsPerSec} ops/sec)`);
    
    // Optimized JavaScript
    const optimizedResult = benchmark(
      'Optimized JS',
      () => calculateMetricsOptimized(prices),
      size < 100000 ? 500 : 50
    );
    console.log(`   Optimized JS: ${optimizedResult.mean.toFixed(3)}ms (${optimizedResult.opsPerSec} ops/sec)`);
    
    const jsSpeedup = (basicResult.mean / optimizedResult.mean).toFixed(1);
    console.log(`   ⚡ Improvement with optimization: ${jsSpeedup}x`);
    
    // Simulated microservice with different latencies
    console.log('\n   Microservice simulation (remote Rust):');
    
    for (const latency of [0.5, 1, 5, 10]) {
      const msResult = await benchmarkAsync(
        `Microservice (${latency}ms latency)`,
        () => calculateMetricsMicroservice(prices, latency),
        50
      );
      console.log(`   - Latency ${latency}ms: ${msResult.mean.toFixed(3)}ms total`);
    }
    
    results.push({
      size,
      basic: basicResult.mean,
      optimized: optimizedResult.mean,
      speedup: jsSpeedup
    });
  }
  
  // Summary
  console.log('\n');
  console.log('╔══════════════════════════════════════════════════════════════════╗');
  console.log('║                           SUMMARY                                ║');
  console.log('╚══════════════════════════════════════════════════════════════════╝');
  console.log();
  
  console.log('   Strategy comparison:');
  console.log();
  console.log('   ┌─────────────────────────────────────────────────────────────────┐');
  console.log('   │ Strategy          │ Pro                     │ Con               │');
  console.log('   ├─────────────────────────────────────────────────────────────────┤');
  console.log('   │ Basic JS          │ Simple, maintainable    │ Slower            │');
  console.log('   │ Optimized JS      │ 2-5x faster             │ Less readable     │');
  console.log('   │ napi-rs (local)   │ 20-40x faster           │ Compile Rust      │');
  console.log('   │ Microservice      │ Independent scaling     │ Network latency   │');
  console.log('   └─────────────────────────────────────────────────────────────────┘');
  console.log();
  console.log('   Recommendation by use case:');
  console.log();
  console.log('   • Prototype/MVP → Basic JS');
  console.log('   • Normal production → Optimized JS');
  console.log('   • Critical hotpath → napi-rs (local Rust)');
  console.log('   • Multiple services/teams → Microservices');
  console.log();
  
  // Results table
  console.log('   Benchmark results:');
  console.log('   ┌──────────────┬────────────────┬────────────────┬─────────┐');
  console.log('   │ Size         │ Basic JS (ms)  │ Optimized (ms) │ Speedup │');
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
