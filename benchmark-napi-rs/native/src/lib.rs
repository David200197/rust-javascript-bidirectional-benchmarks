#![deny(clippy::all)]

use napi::bindgen_prelude::*;
use napi_derive::napi;

/// Métricas financieras calculadas
#[napi(object)]
pub struct FinancialMetrics {
    pub mean: f64,
    pub std_dev: f64,
    pub sharpe_ratio: f64,
    pub max_drawdown: f64,
    pub volatility: f64,
    pub skewness: f64,
}

/// Calcula métricas financieras completas para un array de precios
#[napi]
pub fn calculate_financial_metrics(prices: Vec<f64>) -> FinancialMetrics {
    let n = prices.len() as f64;
    
    // Media
    let mean: f64 = prices.iter().sum::<f64>() / n;
    
    // Desviación estándar
    let variance: f64 = prices.iter()
        .map(|p| (p - mean).powi(2))
        .sum::<f64>() / n;
    let std_dev = variance.sqrt();
    
    // Retornos
    let returns: Vec<f64> = prices.windows(2)
        .map(|w| (w[1] - w[0]) / w[0])
        .collect();
    
    // Sharpe Ratio (anualizado)
    let avg_return: f64 = returns.iter().sum::<f64>() / returns.len() as f64;
    let return_variance: f64 = returns.iter()
        .map(|r| (r - avg_return).powi(2))
        .sum::<f64>() / returns.len() as f64;
    let return_std_dev = return_variance.sqrt();
    let sharpe_ratio = if return_std_dev > 0.0 {
        (avg_return * 252.0) / (return_std_dev * (252.0_f64).sqrt())
    } else {
        0.0
    };
    
    // Max Drawdown
    let mut max_drawdown = 0.0_f64;
    let mut peak = prices[0];
    for price in &prices {
        if *price > peak {
            peak = *price;
        }
        let drawdown = (peak - price) / peak;
        if drawdown > max_drawdown {
            max_drawdown = drawdown;
        }
    }
    
    // Volatilidad anualizada
    let volatility = return_std_dev * (252.0_f64).sqrt();
    
    // Skewness (asimetría)
    let n_returns = returns.len() as f64;
    let skewness = if return_std_dev > 0.0 {
        returns.iter()
            .map(|r| ((r - avg_return) / return_std_dev).powi(3))
            .sum::<f64>() / n_returns
    } else {
        0.0
    };
    
    FinancialMetrics {
        mean,
        std_dev,
        sharpe_ratio,
        max_drawdown,
        volatility,
        skewness,
    }
}

/// Suma simple para verificar que el addon funciona
#[napi]
pub fn sum(a: i32, b: i32) -> i32 {
    a + b
}

/// Fibonacci recursivo optimizado (para benchmark de CPU puro)
#[napi]
pub fn fibonacci(n: u32) -> u64 {
    fn fib_iter(n: u32) -> u64 {
        if n <= 1 {
            return n as u64;
        }
        let mut a = 0u64;
        let mut b = 1u64;
        for _ in 2..=n {
            let temp = a + b;
            a = b;
            b = temp;
        }
        b
    }
    fib_iter(n)
}

/// Ordenamiento de array (para benchmark de memoria)
#[napi]
pub fn sort_numbers(mut numbers: Vec<f64>) -> Vec<f64> {
    numbers.sort_by(|a, b| a.partial_cmp(b).unwrap());
    numbers
}

/// Búsqueda de números primos hasta n (benchmark CPU intensivo)
#[napi]
pub fn count_primes(n: u32) -> u32 {
    if n < 2 {
        return 0;
    }
    
    let mut is_prime = vec![true; (n + 1) as usize];
    is_prime[0] = false;
    is_prime[1] = false;
    
    let sqrt_n = (n as f64).sqrt() as usize;
    for i in 2..=sqrt_n {
        if is_prime[i] {
            for j in ((i * i)..=(n as usize)).step_by(i) {
                is_prime[j] = false;
            }
        }
    }
    
    is_prime.iter().filter(|&&x| x).count() as u32
}

/// Hash simple para benchmark de strings
#[napi]
pub fn hash_string(input: String) -> String {
    let mut hash: u64 = 5381;
    for c in input.bytes() {
        hash = ((hash << 5).wrapping_add(hash)).wrapping_add(c as u64);
    }
    format!("{:016x}", hash)
}

/// Procesa un array de objetos JSON (simulación de procesamiento de datos)
#[napi]
pub fn process_data_batch(data: Vec<serde_json::Value>) -> Vec<serde_json::Value> {
    data.into_iter()
        .filter_map(|item| {
            if let Some(obj) = item.as_object() {
                let mut new_obj = obj.clone();
                // Simular transformación
                if let Some(value) = obj.get("value").and_then(|v| v.as_f64()) {
                    new_obj.insert("processed_value".to_string(), serde_json::json!(value * 1.1));
                    new_obj.insert("timestamp".to_string(), serde_json::json!(chrono_lite_timestamp()));
                }
                Some(serde_json::Value::Object(new_obj))
            } else {
                None
            }
        })
        .collect()
}

fn chrono_lite_timestamp() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}
