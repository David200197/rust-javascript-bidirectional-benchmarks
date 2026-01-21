#!/usr/bin/env node

/**
 * Simple test to verify the native addon works
 */

const jsImpl = require('./js-implementations');

// Try to load the native addon
let rustImpl = null;
const platforms = [
  'financial-metrics.linux-x64-gnu.node',
  'financial-metrics.darwin-arm64.node',
  'financial-metrics.darwin-x64.node',
  'financial-metrics.win32-x64-msvc.node',
];

for (const platform of platforms) {
  try {
    rustImpl = require(`../native/${platform}`);
    console.log(`✅ Native addon loaded: ${platform}`);
    break;
  } catch (e) {
    // Try next
  }
}

if (!rustImpl) {
  console.log('❌ Could not load the native addon');
  console.log('   Run: cd native && npm install && npm run build');
  console.log('');
  console.log('   Testing JavaScript implementation only...');
}

// Test data
const testPrices = [100, 102, 99, 105, 103, 108, 107, 110, 112, 115];

console.log('\n📊 Test: Financial Metrics');
console.log('─'.repeat(50));
console.log('Test data:', testPrices.slice(0, 5).join(', '), '...');

// JavaScript
console.log('\n   JavaScript:');
const jsResult = jsImpl.calculateFinancialMetrics(testPrices);
console.log('   Mean:', jsResult.mean.toFixed(4));
console.log('   StdDev:', jsResult.stdDev.toFixed(4));
console.log('   Sharpe:', jsResult.sharpeRatio.toFixed(4));
console.log('   MaxDD:', jsResult.maxDrawdown.toFixed(4));

// Rust (if available)
if (rustImpl) {
  console.log('\n   Rust:');
  const rustResult = rustImpl.calculateFinancialMetrics(testPrices);
  console.log('   Mean:', rustResult.mean.toFixed(4));
  console.log('   StdDev:', rustResult.stdDev.toFixed(4));
  console.log('   Sharpe:', rustResult.sharpeRatio.toFixed(4));
  console.log('   MaxDD:', rustResult.maxDrawdown.toFixed(4));
  
  // Verify results match
  const tolerance = 0.0001;
  const matches = 
    Math.abs(jsResult.mean - rustResult.mean) < tolerance &&
    Math.abs(jsResult.stdDev - rustResult.stdDev) < tolerance;
  
  if (matches) {
    console.log('\n   ✅ Results match (within tolerance)');
  } else {
    console.log('\n   ⚠️  Results differ slightly');
  }
}

// Test other functions
console.log('\n🔢 Test: Additional Functions');
console.log('─'.repeat(50));

// Sum
console.log('\n   sum(2, 3):');
console.log('   JavaScript:', jsImpl.sum(2, 3));
if (rustImpl) console.log('   Rust:', rustImpl.sum(2, 3));

// Fibonacci
console.log('\n   fibonacci(50):');
console.log('   JavaScript:', jsImpl.fibonacci(50).toString());
if (rustImpl) console.log('   Rust:', rustImpl.fibonacci(50).toString());

// Count primes
console.log('\n   countPrimes(1000):');
console.log('   JavaScript:', jsImpl.countPrimes(1000));
if (rustImpl) console.log('   Rust:', rustImpl.countPrimes(1000));

// Hash
console.log('\n   hashString("hello"):');
console.log('   JavaScript:', jsImpl.hashString('hello'));
if (rustImpl) console.log('   Rust:', rustImpl.hashString('hello'));

console.log('\n✅ Tests completed\n');
