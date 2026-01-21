use deno_core::error::AnyError;
use deno_core::{op2, JsRuntime, RuntimeOptions};
use serde::{Deserialize, Serialize};
use std::time::Instant;

#[derive(Debug, Serialize, Deserialize)]
struct FinancialMetrics {
    mean: f64,
    std_dev: f64,
    sharpe_ratio: f64,
    max_drawdown: f64,
}

// ============================================================================
// OPTIMIZED Rust operations exposed to JavaScript
// ============================================================================

/// Synchronous operation: adds two numbers
#[op2(fast)]
fn op_rust_add(a: f64, b: f64) -> f64 {
    a + b
}

/// Synchronous operation: multiplies two numbers
#[op2(fast)]
fn op_rust_multiply(a: f64, b: f64) -> f64 {
    a * b
}

/// OPTIMIZED: Pre-computed tiers to avoid string allocation
const TIERS: [&str; 4] = ["bronze", "silver", "gold", "platinum"];

/// Operation that simulates database query - OPTIMIZED
#[op2]
#[serde]
fn op_rust_query_user(user_id: i32) -> serde_json::Value {
    let tier = TIERS[user_id as usize % 4];
    serde_json::json!({
        "id": user_id,
        "name": format!("User_{}", user_id),
        "balance": user_id as f64 * 100.0,
        "tier": tier
    })
}

/// NEW: Batch process users - reduces JS<->Rust boundary crossings
#[op2]
#[serde]
fn op_rust_batch_query_users(#[serde] user_ids: Vec<i32>) -> Vec<serde_json::Value> {
    user_ids.iter().map(|&id| {
        let tier = TIERS[id as usize % 4];
        serde_json::json!({
            "id": id,
            "name": format!("User_{}", id),
            "balance": id as f64 * 100.0,
            "tier": tier
        })
    }).collect()
}

/// NEW: Process entire payment batch in Rust
#[op2]
#[serde]
fn op_rust_process_payments(#[serde] requests: Vec<PaymentRequest>) -> Vec<PaymentResult> {
    const FEES: [f64; 4] = [0.035, 0.03, 0.025, 0.02]; // bronze, silver, gold, platinum
    const TIER_DISCOUNTS: [f64; 4] = [0.05, 0.10, 0.15, 0.20];
    
    requests.iter().map(|req| {
        let tier_idx = req.user_id as usize % 4;
        let mut discount = TIER_DISCOUNTS[tier_idx];
        
        if req.items > 10 { discount += 0.02; }
        if req.items > 50 { discount += 0.03; }
        if req.amount > 1000.0 { discount += 0.05; }
        
        let discount_amount = req.amount * discount;
        let fee = req.amount * FEES[tier_idx];
        let total = req.amount - discount_amount + fee;
        
        PaymentResult {
            user_id: req.user_id,
            discount: discount_amount,
            fee,
            total,
            tier: TIERS[tier_idx].to_string(),
        }
    }).collect()
}

#[derive(Debug, Serialize, Deserialize)]
struct PaymentRequest {
    user_id: i32,
    amount: f64,
    items: i32,
}

#[derive(Debug, Serialize, Deserialize)]
struct PaymentResult {
    user_id: i32,
    discount: f64,
    fee: f64,
    total: f64,
    tier: String,
}

// Extension that registers the operations
deno_core::extension!(
    benchmark_ops,
    ops = [
        op_rust_add, 
        op_rust_multiply, 
        op_rust_query_user,
        op_rust_batch_query_users,
        op_rust_process_payments
    ]
);

// ============================================================================
// OPTIMIZED Helper functions
// ============================================================================

fn create_runtime() -> JsRuntime {
    JsRuntime::new(RuntimeOptions {
        extensions: vec![benchmark_ops::init_ops()],
        ..Default::default()
    })
}

fn generate_prices(n: usize) -> Vec<f64> {
    let mut prices = Vec::with_capacity(n);
    prices.push(100.0);
    let mut rng_state: u64 = 12345;
    
    for _ in 1..n {
        rng_state = rng_state.wrapping_mul(1103515245).wrapping_add(12345);
        let random = ((rng_state >> 16) as f64) / 65535.0;
        let change = (random - 0.48) * 2.0;
        let new_price = (prices.last().unwrap() * (1.0 + change / 100.0)).max(1.0);
        prices.push(new_price);
    }
    
    prices
}

/// OPTIMIZED: Single-pass algorithm where possible
fn calculate_metrics_rust_optimized(prices: &[f64]) -> FinancialMetrics {
    let n = prices.len();
    let n_f64 = n as f64;
    
    // First pass: mean and max_drawdown (can be combined)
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
    
    // Second pass: variance (needs mean first)
    let mut variance_sum = 0.0;
    for &price in prices {
        let diff = price - mean;
        variance_sum += diff * diff;
    }
    let std_dev = (variance_sum / n_f64).sqrt();
    
    // Returns calculation - optimized with pre-allocated vector
    let returns_len = n - 1;
    let mut returns = Vec::with_capacity(returns_len);
    let mut return_sum = 0.0;
    
    for i in 0..returns_len {
        let ret = (prices[i + 1] - prices[i]) / prices[i];
        returns.push(ret);
        return_sum += ret;
    }
    let avg_return = return_sum / returns_len as f64;
    
    // Return variance
    let mut return_variance_sum = 0.0;
    for &ret in &returns {
        let diff = ret - avg_return;
        return_variance_sum += diff * diff;
    }
    let return_std_dev = (return_variance_sum / returns_len as f64).sqrt();
    
    let sharpe_ratio = if return_std_dev > 0.0 {
        (avg_return * 252.0) / (return_std_dev * 15.874507866387544) // sqrt(252) precomputed
    } else {
        0.0
    };
    
    FinancialMetrics { mean, std_dev, sharpe_ratio, max_drawdown }
}

// ============================================================================
// Main - OPTIMIZED BENCHMARKS
// ============================================================================

#[tokio::main]
async fn main() -> Result<(), AnyError> {
    println!();
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║     BENCHMARK OPTIMIZADO: Rust + JavaScript (deno_core)          ║");
    println!("╚══════════════════════════════════════════════════════════════════╝");
    println!();

    // ========================================================================
    // Test 1: Runtime initialization time (unchanged)
    // ========================================================================
    println!("⏱️  Test 1: Runtime Initialization Time");
    println!("{}", "─".repeat(60));

    let iterations = 100;
    let mut times: Vec<f64> = Vec::with_capacity(iterations);

    for _ in 0..iterations {
        let start = Instant::now();
        let _runtime = create_runtime();
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    let mean = times.iter().sum::<f64>() / times.len() as f64;
    let min = times.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = times.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    
    println!("   V8 Runtime Initialization:");
    println!("   - Mean:  {:.3} ms", mean);
    println!("   - Min:   {:.3} ms", min);
    println!("   - Max:   {:.3} ms", max);

    // ========================================================================
    // Test 2: OPTIMIZED - Reuse runtime + optimized JS
    // ========================================================================
    println!();
    println!("📦 Test 2: JavaScript Code Execution (OPTIMIZED)");
    println!("{}", "─".repeat(60));

    // OPTIMIZED JavaScript code - uses loops instead of reduce, no Math.pow
    let js_financial_code_optimized = r#"
        function calculateMetricsOptimized(prices) {
            const n = prices.length;
            
            // Single pass: mean + max drawdown
            let sum = 0;
            let maxDrawdown = 0;
            let peak = prices[0];
            
            for (let i = 0; i < n; i++) {
                sum += prices[i];
                if (prices[i] > peak) peak = prices[i];
                const drawdown = (peak - prices[i]) / peak;
                if (drawdown > maxDrawdown) maxDrawdown = drawdown;
            }
            const mean = sum / n;
            
            // Second pass: variance
            let varianceSum = 0;
            for (let i = 0; i < n; i++) {
                const diff = prices[i] - mean;
                varianceSum += diff * diff;
            }
            const stdDev = Math.sqrt(varianceSum / n);
            
            // Returns - pre-sized approach
            const returnsLen = n - 1;
            let returnSum = 0;
            const returns = new Float64Array(returnsLen);
            
            for (let i = 0; i < returnsLen; i++) {
                returns[i] = (prices[i + 1] - prices[i]) / prices[i];
                returnSum += returns[i];
            }
            const avgReturn = returnSum / returnsLen;
            
            // Return variance
            let returnVarianceSum = 0;
            for (let i = 0; i < returnsLen; i++) {
                const diff = returns[i] - avgReturn;
                returnVarianceSum += diff * diff;
            }
            const returnStdDev = Math.sqrt(returnVarianceSum / returnsLen);
            const sharpeRatio = (avgReturn * 252) / (returnStdDev * 15.874507866387544);
            
            return { mean, stdDev, sharpeRatio, maxDrawdown };
        }
    "#;

    let test_sizes = [1000, 10000, 100000];
    
    for size in test_sizes {
        println!("\n   Array size: {} elements", size);
        
        let prices = generate_prices(size);
        let prices_json = serde_json::to_string(&prices)?;
        
        // OPTIMIZED: Reuse the same runtime
        let mut runtime = create_runtime();
        runtime.execute_script("<setup>", js_financial_code_optimized.to_string())?;
        
        let iterations = 50;
        let mut times_js: Vec<f64> = Vec::with_capacity(iterations);
        
        // Warmup
        let warmup_code = format!("calculateMetricsOptimized({})", prices_json);
        for _ in 0..5 {
            runtime.execute_script("<warmup>", warmup_code.clone())?;
        }
        
        // Benchmark with reused runtime
        for _ in 0..iterations {
            let code = format!("calculateMetricsOptimized({})", prices_json);
            let start = Instant::now();
            runtime.execute_script("<bench>", code)?;
            times_js.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        
        let mean_js = times_js.iter().sum::<f64>() / times_js.len() as f64;
        println!("   JS Optimizado (runtime reutilizado): {:.3} ms ({:.0} ops/sec)", mean_js, 1000.0 / mean_js);
        
        // Benchmark pure Rust
        let mut times_rust: Vec<f64> = Vec::with_capacity(iterations);
        
        // Warmup Rust
        for _ in 0..5 {
            let _ = calculate_metrics_rust_optimized(&prices);
        }
        
        for _ in 0..iterations {
            let start = Instant::now();
            let _result = calculate_metrics_rust_optimized(&prices);
            times_rust.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        
        let mean_rust = times_rust.iter().sum::<f64>() / times_rust.len() as f64;
        println!("   Rust puro:                           {:.3} ms ({:.0} ops/sec)", mean_rust, 1000.0 / mean_rust);
        
        if mean_rust > 0.0 {
            let overhead = mean_js / mean_rust;
            println!("   V8 Overhead:                         {:.1}x", overhead);
        }
    }

    // ========================================================================
    // Test 3: OPTIMIZED ops - batch processing
    // ========================================================================
    println!();
    println!("🔄 Test 3: Operaciones bidireccionales (OPTIMIZADO con batch)");
    println!("{}", "─".repeat(60));

    // Original: individual calls - setup once, call function multiple times
    let js_individual_setup = r#"
        const { op_rust_add, op_rust_multiply, op_rust_query_user } = Deno.core.ops;
        
        function runIndividualOps() {
            let results = [];
            for (let i = 0; i < 1000; i++) {
                const user = op_rust_query_user(i);
                const withBonus = op_rust_add(user.balance, 100);
                const final_amount = op_rust_multiply(withBonus, 1.1);
                results.push({ user, final_amount });
            }
            return results.length;
        }
    "#;

    // Optimized: batch call
    let js_batch_setup = r#"
        const { op_rust_batch_query_users, op_rust_add, op_rust_multiply } = Deno.core.ops;
        
        function runBatchOps() {
            const userIds = Array.from({length: 1000}, (_, i) => i);
            const users = op_rust_batch_query_users(userIds);
            
            let results = [];
            for (let i = 0; i < users.length; i++) {
                const user = users[i];
                const withBonus = op_rust_add(user.balance, 100);
                const final_amount = op_rust_multiply(withBonus, 1.1);
                results.push({ user, final_amount });
            }
            return results.length;
        }
    "#;

    let iterations = 100;
    
    // Individual ops - create runtime, setup, then call function
    let mut runtime = create_runtime();
    runtime.execute_script("<setup>", js_individual_setup.to_string())?;
    
    let mut times_individual: Vec<f64> = Vec::with_capacity(iterations);
    
    // Warmup
    for _ in 0..5 { runtime.execute_script("<w>", "runIndividualOps()".to_string())?; }
    
    for _ in 0..iterations {
        let start = Instant::now();
        runtime.execute_script("<bench>", "runIndividualOps()".to_string())?;
        times_individual.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    
    let mean_individual = times_individual.iter().sum::<f64>() / times_individual.len() as f64;
    
    // Batch ops - create new runtime for this test
    let mut runtime = create_runtime();
    runtime.execute_script("<setup>", js_batch_setup.to_string())?;
    
    let mut times_batch: Vec<f64> = Vec::with_capacity(iterations);
    
    // Warmup
    for _ in 0..5 { runtime.execute_script("<w>", "runBatchOps()".to_string())?; }
    
    for _ in 0..iterations {
        let start = Instant::now();
        runtime.execute_script("<bench>", "runBatchOps()".to_string())?;
        times_batch.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    
    let mean_batch = times_batch.iter().sum::<f64>() / times_batch.len() as f64;
    
    println!("\n   1000 usuarios procesados:");
    println!("   - Llamadas individuales: {:.3} ms ({:.0} ops/sec)", mean_individual, 1000.0 * 1000.0 / mean_individual);
    println!("   - Llamada batch:         {:.3} ms ({:.0} ops/sec)", mean_batch, 1000.0 * 1000.0 / mean_batch);
    println!("   - Mejora batch:          {:.1}x", mean_individual / mean_batch);

    // ========================================================================
    // Test 4: OPTIMIZED Plugin - full Rust processing
    // ========================================================================
    println!();
    println!("🔌 Test 4: Sistema de plugins (COMPARACIÓN: JS vs Rust)");
    println!("{}", "─".repeat(60));

    // JS-heavy version - setup once
    let plugin_js_setup = r#"
        const { op_rust_query_user } = Deno.core.ops;
        
        const CONFIG = {
            fees: { bronze: 0.035, silver: 0.03, gold: 0.025, platinum: 0.02 },
        };
        const TIER_DISCOUNTS = { bronze: 0.05, silver: 0.10, gold: 0.15, platinum: 0.20 };

        function processPayment(userId, amount, items) {
            const user = op_rust_query_user(userId);
            let discount = TIER_DISCOUNTS[user.tier] || 0;
            if (items > 10) discount += 0.02;
            if (items > 50) discount += 0.03;
            if (amount > 1000) discount += 0.05;
            
            const discountAmount = amount * discount;
            const fee = amount * CONFIG.fees[user.tier];
            const total = amount - discountAmount + fee;
            
            return { userId, discount: discountAmount, fee, total, tier: user.tier };
        }

        function runJsHeavy() {
            let payments = [];
            for (let i = 0; i < 500; i++) {
                payments.push(processPayment(i, 100 + i * 10, i % 100));
            }
            return payments.length;
        }
    "#;

    // Rust-heavy version - setup once
    let plugin_rust_setup = r#"
        const { op_rust_process_payments } = Deno.core.ops;
        
        function runRustHeavy() {
            const requests = [];
            for (let i = 0; i < 500; i++) {
                requests.push({ user_id: i, amount: 100 + i * 10, items: i % 100 });
            }
            const payments = op_rust_process_payments(requests);
            return payments.length;
        }
    "#;

    let iterations = 100;
    
    // JS-heavy
    let mut runtime = create_runtime();
    runtime.execute_script("<setup>", plugin_js_setup.to_string())?;
    let mut times_js_heavy: Vec<f64> = Vec::with_capacity(iterations);
    
    for _ in 0..5 { runtime.execute_script("<w>", "runJsHeavy()".to_string())?; }
    for _ in 0..iterations {
        let start = Instant::now();
        runtime.execute_script("<bench>", "runJsHeavy()".to_string())?;
        times_js_heavy.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    let mean_js_heavy = times_js_heavy.iter().sum::<f64>() / times_js_heavy.len() as f64;
    
    // Rust-heavy
    let mut runtime = create_runtime();
    runtime.execute_script("<setup>", plugin_rust_setup.to_string())?;
    let mut times_rust_heavy: Vec<f64> = Vec::with_capacity(iterations);
    
    for _ in 0..5 { runtime.execute_script("<w>", "runRustHeavy()".to_string())?; }
    for _ in 0..iterations {
        let start = Instant::now();
        runtime.execute_script("<bench>", "runRustHeavy()".to_string())?;
        times_rust_heavy.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    let mean_rust_heavy = times_rust_heavy.iter().sum::<f64>() / times_rust_heavy.len() as f64;
    
    println!("\n   Plugin de pagos (500 transacciones por batch):");
    println!("   - Lógica en JS:   {:.3} ms ({:.0} pagos/sec)", mean_js_heavy, 500.0 * 1000.0 / mean_js_heavy);
    println!("   - Lógica en Rust: {:.3} ms ({:.0} pagos/sec)", mean_rust_heavy, 500.0 * 1000.0 / mean_rust_heavy);
    println!("   - Mejora Rust:    {:.1}x", mean_js_heavy / mean_rust_heavy);

    // ========================================================================
    // Test 5: Runtime reuse comparison (enhanced)
    // ========================================================================
    println!();
    println!("♻️  Test 5: Impacto de reutilizar runtime");
    println!("{}", "─".repeat(60));

    let simple_code = "1 + 1";
    let iterations = 1000;
    
    let start = Instant::now();
    for _ in 0..iterations {
        let mut runtime = create_runtime();
        runtime.execute_script("<new>", simple_code.to_string())?;
    }
    let time_new = start.elapsed().as_secs_f64() * 1000.0;
    
    let mut runtime = create_runtime();
    let start = Instant::now();
    for _ in 0..iterations {
        runtime.execute_script("<reuse>", simple_code.to_string())?;
    }
    let time_reuse = start.elapsed().as_secs_f64() * 1000.0;
    
    println!("\n   {} ejecuciones de código simple:", iterations);
    println!("   - Runtime nuevo cada vez:  {:.1} ms ({:.0} ops/sec)", time_new, iterations as f64 * 1000.0 / time_new);
    println!("   - Runtime reutilizado:     {:.1} ms ({:.0} ops/sec)", time_reuse, iterations as f64 * 1000.0 / time_reuse);
    println!("   - Mejora por reutilizar:   {:.1}x", time_new / time_reuse);

    // ========================================================================
    // Summary
    // ========================================================================
    println!();
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║                    RESUMEN DE OPTIMIZACIONES                     ║");
    println!("╚══════════════════════════════════════════════════════════════════╝");
    println!();
    println!("   🎯 Optimizaciones aplicadas:");
    println!("   1. Reutilización del runtime V8 (evita init de ~6ms)");
    println!("   2. Código JS optimizado (bucles simples, Float64Array)");
    println!("   3. Procesamiento batch (reduce cruces JS<->Rust)");
    println!("   4. Lógica pesada movida a Rust (op_rust_process_payments)");
    println!();
    println!("   📊 Mejores prácticas:");
    println!("   - SIEMPRE reutilizar el runtime V8");
    println!("   - Usar operaciones batch para múltiples items");
    println!("   - Mover cálculos pesados a Rust ops");
    println!("   - JS solo para orquestación y lógica ligera");
    println!();

    Ok(())
}