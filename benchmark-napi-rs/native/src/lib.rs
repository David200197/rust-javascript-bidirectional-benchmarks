#![deny(clippy::all)]

use napi::bindgen_prelude::*;
use napi_derive::napi;
use rayon::prelude::*;

/// Calculated financial metrics
#[napi(object)]
pub struct FinancialMetrics {
    pub mean: f64,
    pub std_dev: f64,
    pub sharpe_ratio: f64,
    pub max_drawdown: f64,
    pub volatility: f64,
    pub skewness: f64,
}

// Pre-computed constant
const SQRT_252: f64 = 15.874507866387544;

/// OPTIMIZED: Calculates complete financial metrics using parallel processing for large arrays
#[napi]
pub fn calculate_financial_metrics(prices: Vec<f64>) -> FinancialMetrics {
    let n = prices.len();
    
    // Use parallel processing for large arrays (>50k elements)
    if n > 50000 {
        calculate_financial_metrics_parallel(&prices)
    } else {
        calculate_financial_metrics_sequential(&prices)
    }
}

/// Sequential version for smaller arrays (avoids thread overhead)
fn calculate_financial_metrics_sequential(prices: &[f64]) -> FinancialMetrics {
    let n = prices.len();
    let n_f64 = n as f64;
    
    // First pass: mean + max_drawdown combined
    let mut sum = 0.0;
    let mut max_drawdown = 0.0_f64;
    let mut peak = prices[0];
    
    for &price in prices {
        sum += price;
        if price > peak { peak = price; }
        let drawdown = (peak - price) / peak;
        if drawdown > max_drawdown { max_drawdown = drawdown; }
    }
    let mean = sum / n_f64;
    
    // Second pass: variance
    let mut variance_sum = 0.0;
    for &price in prices {
        let diff = price - mean;
        variance_sum += diff * diff;
    }
    let std_dev = (variance_sum / n_f64).sqrt();
    
    // Returns calculation with pre-allocated capacity
    let returns_len = n - 1;
    let mut returns = Vec::with_capacity(returns_len);
    let mut return_sum = 0.0;
    
    for i in 0..returns_len {
        let ret = (prices[i + 1] - prices[i]) / prices[i];
        returns.push(ret);
        return_sum += ret;
    }
    let avg_return = return_sum / returns_len as f64;
    
    // Return variance + skewness in single pass
    let mut return_variance_sum = 0.0;
    let mut skewness_sum = 0.0;
    
    for &ret in &returns {
        let diff = ret - avg_return;
        let diff_squared = diff * diff;
        return_variance_sum += diff_squared;
    }
    
    let return_std_dev = (return_variance_sum / returns_len as f64).sqrt();
    
    // Skewness (third moment)
    if return_std_dev > 0.0 {
        for &ret in &returns {
            let normalized = (ret - avg_return) / return_std_dev;
            skewness_sum += normalized * normalized * normalized;
        }
    }
    let skewness = skewness_sum / returns_len as f64;
    
    let sharpe_ratio = if return_std_dev > 0.0 {
        (avg_return * 252.0) / (return_std_dev * SQRT_252)
    } else {
        0.0
    };
    
    let volatility = return_std_dev * SQRT_252;
    
    FinancialMetrics {
        mean,
        std_dev,
        sharpe_ratio,
        max_drawdown,
        volatility,
        skewness,
    }
}

/// Parallel version for large arrays using rayon
fn calculate_financial_metrics_parallel(prices: &[f64]) -> FinancialMetrics {
    let n = prices.len();
    let n_f64 = n as f64;
    
    // Parallel sum for mean
    let sum: f64 = prices.par_iter().sum();
    let mean = sum / n_f64;
    
    // Parallel max_drawdown (requires sequential peak tracking, so we chunk it)
    let max_drawdown = calculate_max_drawdown_parallel(prices);
    
    // Parallel variance
    let variance_sum: f64 = prices.par_iter()
        .map(|&price| {
            let diff = price - mean;
            diff * diff
        })
        .sum();
    let std_dev = (variance_sum / n_f64).sqrt();
    
    // Returns calculation - parallel
    let returns: Vec<f64> = prices.par_windows(2)
        .map(|w| (w[1] - w[0]) / w[0])
        .collect();
    
    let return_sum: f64 = returns.par_iter().sum();
    let avg_return = return_sum / returns.len() as f64;
    
    // Parallel return variance
    let return_variance_sum: f64 = returns.par_iter()
        .map(|&ret| {
            let diff = ret - avg_return;
            diff * diff
        })
        .sum();
    
    let return_std_dev = (return_variance_sum / returns.len() as f64).sqrt();
    
    // Parallel skewness
    let skewness_sum: f64 = if return_std_dev > 0.0 {
        returns.par_iter()
            .map(|&ret| {
                let normalized = (ret - avg_return) / return_std_dev;
                normalized * normalized * normalized
            })
            .sum()
    } else {
        0.0
    };
    let skewness = skewness_sum / returns.len() as f64;
    
    let sharpe_ratio = if return_std_dev > 0.0 {
        (avg_return * 252.0) / (return_std_dev * SQRT_252)
    } else {
        0.0
    };
    
    let volatility = return_std_dev * SQRT_252;
    
    FinancialMetrics {
        mean,
        std_dev,
        sharpe_ratio,
        max_drawdown,
        volatility,
        skewness,
    }
}

/// Parallel max drawdown using chunked approach
fn calculate_max_drawdown_parallel(prices: &[f64]) -> f64 {
    // For max drawdown, we need sequential peak tracking
    // But we can parallelize by chunks and merge
    const CHUNK_SIZE: usize = 10000;
    
    if prices.len() <= CHUNK_SIZE {
        // Sequential for small arrays
        let mut max_dd = 0.0_f64;
        let mut peak = prices[0];
        for &price in prices {
            if price > peak { peak = price; }
            let dd = (peak - price) / peak;
            if dd > max_dd { max_dd = dd; }
        }
        return max_dd;
    }
    
    // For large arrays, we compute local max drawdowns and then merge
    let mut global_max_dd = 0.0_f64;
    let mut global_peak = prices[0];
    
    for chunk in prices.chunks(CHUNK_SIZE) {
        let chunk_start_peak = global_peak;
        let mut local_peak = chunk_start_peak;
        let mut local_max_dd = 0.0_f64;
        
        for &price in chunk {
            if price > local_peak { local_peak = price; }
            let dd = (local_peak - price) / local_peak;
            if dd > local_max_dd { local_max_dd = dd; }
        }
        
        if local_max_dd > global_max_dd { global_max_dd = local_max_dd; }
        global_peak = local_peak;
    }
    
    global_max_dd
}

/// Simple sum to verify the addon works
#[napi]
pub fn sum(a: i32, b: i32) -> i32 {
    a + b
}

/// OPTIMIZED: Fibonacci iterativo (already optimal)
#[napi]
pub fn fibonacci(n: u32) -> u64 {
    if n <= 1 {
        return n as u64;
    }
    let mut a = 0u64;
    let mut b = 1u64;
    for _ in 2..=n {
        let temp = a.wrapping_add(b);
        a = b;
        b = temp;
    }
    b
}

/// OPTIMIZED: Array sorting with parallel sort for large arrays
#[napi]
pub fn sort_numbers(mut numbers: Vec<f64>) -> Vec<f64> {
    if numbers.len() > 10000 {
        // Parallel sort for large arrays
        numbers.par_sort_by(|a, b| a.partial_cmp(b).unwrap());
    } else {
        numbers.sort_by(|a, b| a.partial_cmp(b).unwrap());
    }
    numbers
}

/// OPTIMIZED: Prime counting with parallel sieve for large n
#[napi]
pub fn count_primes(n: u32) -> u32 {
    if n < 2 {
        return 0;
    }
    
    let mut is_prime = vec![true; (n + 1) as usize];
    is_prime[0] = false;
    is_prime[1] = false;
    
    let sqrt_n = (n as f64).sqrt() as usize;
    
    // Sequential sieve up to sqrt(n)
    for i in 2..=sqrt_n {
        if is_prime[i] {
            for j in ((i * i)..=(n as usize)).step_by(i) {
                is_prime[j] = false;
            }
        }
    }
    
    // Parallel count
    if n > 100000 {
        is_prime.par_iter().filter(|&&x| x).count() as u32
    } else {
        is_prime.iter().filter(|&&x| x).count() as u32
    }
}

/// OPTIMIZED: Hash with unrolled loop
#[napi]
pub fn hash_string(input: String) -> String {
    let bytes = input.as_bytes();
    let mut hash: u64 = 5381;
    
    // Process 4 bytes at a time when possible
    let chunks = bytes.chunks_exact(4);
    let remainder = chunks.remainder();
    
    for chunk in chunks {
        hash = ((hash << 5).wrapping_add(hash)).wrapping_add(chunk[0] as u64);
        hash = ((hash << 5).wrapping_add(hash)).wrapping_add(chunk[1] as u64);
        hash = ((hash << 5).wrapping_add(hash)).wrapping_add(chunk[2] as u64);
        hash = ((hash << 5).wrapping_add(hash)).wrapping_add(chunk[3] as u64);
    }
    
    for &c in remainder {
        hash = ((hash << 5).wrapping_add(hash)).wrapping_add(c as u64);
    }
    
    format!("{:016x}", hash)
}

/// Processes an array of JSON objects (data processing simulation)
#[napi]
pub fn process_data_batch(data: Vec<serde_json::Value>) -> Vec<serde_json::Value> {
    let timestamp = chrono_lite_timestamp();
    
    // Use parallel processing for large batches
    if data.len() > 1000 {
        data.into_par_iter()
            .filter_map(|item| process_single_item(item, timestamp))
            .collect()
    } else {
        data.into_iter()
            .filter_map(|item| process_single_item(item, timestamp))
            .collect()
    }
}

fn process_single_item(item: serde_json::Value, timestamp: u64) -> Option<serde_json::Value> {
    if let Some(obj) = item.as_object() {
        let mut new_obj = obj.clone();
        if let Some(value) = obj.get("value").and_then(|v| v.as_f64()) {
            new_obj.insert("processed_value".to_string(), serde_json::json!(value * 1.1));
            new_obj.insert("timestamp".to_string(), serde_json::json!(timestamp));
        }
        Some(serde_json::Value::Object(new_obj))
    } else {
        None
    }
}

fn chrono_lite_timestamp() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

// ============================================================================
// NEW: Batch operations for reduced JS<->Rust overhead
// ============================================================================

/// Batch calculate metrics for multiple price arrays
#[napi]
pub fn batch_calculate_metrics(price_arrays: Vec<Vec<f64>>) -> Vec<FinancialMetrics> {
    price_arrays.par_iter()
        .map(|prices| calculate_financial_metrics_sequential(prices))
        .collect()
}

/// Batch hash multiple strings
#[napi]
pub fn batch_hash_strings(inputs: Vec<String>) -> Vec<String> {
    if inputs.len() > 100 {
        inputs.into_par_iter()
            .map(|s| hash_string(s))
            .collect()
    } else {
        inputs.into_iter()
            .map(|s| hash_string(s))
            .collect()
    }
}
