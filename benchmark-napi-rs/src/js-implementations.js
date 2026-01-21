/**
 * Implementaciones JavaScript puras de las funciones de benchmark
 * Para comparar con las versiones Rust
 */

/**
 * Calcula métricas financieras completas
 * @param {number[]} prices - Array de precios
 * @returns {Object} Métricas calculadas
 */
function calculateFinancialMetrics(prices) {
  const n = prices.length;
  
  // Media
  const mean = prices.reduce((a, b) => a + b, 0) / n;
  
  // Desviación estándar
  const squaredDiffs = prices.map(p => Math.pow(p - mean, 2));
  const variance = squaredDiffs.reduce((a, b) => a + b, 0) / n;
  const stdDev = Math.sqrt(variance);
  
  // Retornos
  const returns = [];
  for (let i = 1; i < n; i++) {
    returns.push((prices[i] - prices[i-1]) / prices[i-1]);
  }
  
  // Sharpe Ratio (anualizado)
  const avgReturn = returns.reduce((a, b) => a + b, 0) / returns.length;
  const returnVariance = returns
    .map(r => Math.pow(r - avgReturn, 2))
    .reduce((a, b) => a + b, 0) / returns.length;
  const returnStdDev = Math.sqrt(returnVariance);
  const sharpeRatio = returnStdDev > 0 
    ? (avgReturn * 252) / (returnStdDev * Math.sqrt(252))
    : 0;
  
  // Max Drawdown
  let maxDrawdown = 0;
  let peak = prices[0];
  for (const price of prices) {
    if (price > peak) peak = price;
    const drawdown = (peak - price) / peak;
    if (drawdown > maxDrawdown) maxDrawdown = drawdown;
  }
  
  // Volatilidad anualizada
  const volatility = returnStdDev * Math.sqrt(252);
  
  // Skewness
  const skewness = returnStdDev > 0
    ? returns.reduce((sum, r) => sum + Math.pow((r - avgReturn) / returnStdDev, 3), 0) / returns.length
    : 0;
  
  return { mean, stdDev, sharpeRatio, maxDrawdown, volatility, skewness };
}

/**
 * Suma simple
 */
function sum(a, b) {
  return a + b;
}

/**
 * Fibonacci iterativo
 */
function fibonacci(n) {
  if (n <= 1) return BigInt(n);
  let a = 0n;
  let b = 1n;
  for (let i = 2; i <= n; i++) {
    const temp = a + b;
    a = b;
    b = temp;
  }
  return b;
}

/**
 * Ordenamiento de array
 */
function sortNumbers(numbers) {
  return [...numbers].sort((a, b) => a - b);
}

/**
 * Cuenta números primos hasta n (Criba de Eratóstenes)
 */
function countPrimes(n) {
  if (n < 2) return 0;
  
  const isPrime = new Array(n + 1).fill(true);
  isPrime[0] = false;
  isPrime[1] = false;
  
  const sqrtN = Math.floor(Math.sqrt(n));
  for (let i = 2; i <= sqrtN; i++) {
    if (isPrime[i]) {
      for (let j = i * i; j <= n; j += i) {
        isPrime[j] = false;
      }
    }
  }
  
  return isPrime.filter(x => x).length;
}

/**
 * Hash simple de string
 */
function hashString(input) {
  let hash = 5381n;
  for (let i = 0; i < input.length; i++) {
    const c = BigInt(input.charCodeAt(i));
    hash = ((hash << 5n) + hash) + c;
    hash = hash & 0xFFFFFFFFFFFFFFFFn; // Mantener en 64 bits
  }
  return hash.toString(16).padStart(16, '0');
}

/**
 * Procesa un batch de datos
 */
function processDataBatch(data) {
  return data
    .filter(item => typeof item === 'object' && item !== null)
    .map(item => {
      if (typeof item.value === 'number') {
        return {
          ...item,
          processed_value: item.value * 1.1,
          timestamp: Date.now()
        };
      }
      return item;
    });
}

module.exports = {
  calculateFinancialMetrics,
  sum,
  fibonacci,
  sortNumbers,
  countPrimes,
  hashString,
  processDataBatch
};
