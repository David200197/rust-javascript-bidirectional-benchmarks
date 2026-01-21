#!/usr/bin/env node

/**
 * Test simple para verificar que el addon nativo funciona
 */

const jsImpl = require('./js-implementations');

// Intentar cargar el addon nativo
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
    console.log(`✅ Addon nativo cargado: ${platform}`);
    break;
  } catch (e) {
    // Intentar siguiente
  }
}

if (!rustImpl) {
  console.log('❌ No se pudo cargar el addon nativo');
  console.log('   Ejecuta: cd native && npm install && npm run build');
  console.log('');
  console.log('   Probando solo implementación JavaScript...');
}

// Test data
const testPrices = [100, 102, 99, 105, 103, 108, 107, 110, 112, 115];

console.log('\n📊 Test: Métricas Financieras');
console.log('─'.repeat(50));
console.log('Datos de prueba:', testPrices.slice(0, 5).join(', '), '...');

// JavaScript
console.log('\n   JavaScript:');
const jsResult = jsImpl.calculateFinancialMetrics(testPrices);
console.log('   Mean:', jsResult.mean.toFixed(4));
console.log('   StdDev:', jsResult.stdDev.toFixed(4));
console.log('   Sharpe:', jsResult.sharpeRatio.toFixed(4));
console.log('   MaxDD:', jsResult.maxDrawdown.toFixed(4));

// Rust (si está disponible)
if (rustImpl) {
  console.log('\n   Rust:');
  const rustResult = rustImpl.calculateFinancialMetrics(testPrices);
  console.log('   Mean:', rustResult.mean.toFixed(4));
  console.log('   StdDev:', rustResult.stdDev.toFixed(4));
  console.log('   Sharpe:', rustResult.sharpeRatio.toFixed(4));
  console.log('   MaxDD:', rustResult.maxDrawdown.toFixed(4));
  
  // Verificar que los resultados son iguales
  const tolerance = 0.0001;
  const matches = 
    Math.abs(jsResult.mean - rustResult.mean) < tolerance &&
    Math.abs(jsResult.stdDev - rustResult.stdDev) < tolerance;
  
  if (matches) {
    console.log('\n   ✅ Los resultados coinciden (dentro de tolerancia)');
  } else {
    console.log('\n   ⚠️  Los resultados difieren ligeramente');
  }
}

// Test otras funciones
console.log('\n🔢 Test: Funciones adicionales');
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

console.log('\n✅ Tests completados\n');
