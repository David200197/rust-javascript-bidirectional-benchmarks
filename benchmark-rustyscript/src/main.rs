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
// Operaciones de Rust expuestas a JavaScript
// ============================================================================

/// Operación síncrona: suma dos números
#[op2(fast)]
fn op_rust_add(a: f64, b: f64) -> f64 {
    a + b
}

/// Operación síncrona: multiplica dos números
#[op2(fast)]
fn op_rust_multiply(a: f64, b: f64) -> f64 {
    a * b
}

/// Operación que simula query a base de datos
#[op2]
#[serde]
fn op_rust_query_user(user_id: i32) -> serde_json::Value {
    let tiers = ["bronze", "silver", "gold", "platinum"];
    let tier = tiers[user_id as usize % 4];
    serde_json::json!({
        "id": user_id,
        "name": format!("User_{}", user_id),
        "balance": user_id as f64 * 100.0,
        "tier": tier
    })
}

// Extensión que registra las operaciones
deno_core::extension!(
    benchmark_ops,
    ops = [op_rust_add, op_rust_multiply, op_rust_query_user]
);

// ============================================================================
// Funciones auxiliares
// ============================================================================

fn create_runtime() -> JsRuntime {
    JsRuntime::new(RuntimeOptions {
        extensions: vec![benchmark_ops::init_ops()],
        ..Default::default()
    })
}

fn generate_prices(n: usize) -> Vec<f64> {
    let mut prices = vec![100.0];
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

fn calculate_metrics_rust(prices: &[f64]) -> FinancialMetrics {
    let n = prices.len() as f64;
    let mean = prices.iter().sum::<f64>() / n;
    
    let variance = prices.iter().map(|p| (p - mean).powi(2)).sum::<f64>() / n;
    let std_dev = variance.sqrt();
    
    let returns: Vec<f64> = prices.windows(2).map(|w| (w[1] - w[0]) / w[0]).collect();
    
    let avg_return = returns.iter().sum::<f64>() / returns.len() as f64;
    let return_variance = returns.iter().map(|r| (r - avg_return).powi(2)).sum::<f64>() / returns.len() as f64;
    let return_std_dev = return_variance.sqrt();
    let sharpe_ratio = if return_std_dev > 0.0 {
        (avg_return * 252.0) / (return_std_dev * 252.0_f64.sqrt())
    } else {
        0.0
    };
    
    let mut max_drawdown = 0.0_f64;
    let mut peak = prices[0];
    for &price in prices {
        if price > peak { peak = price; }
        let drawdown = (peak - price) / peak;
        if drawdown > max_drawdown { max_drawdown = drawdown; }
    }
    
    FinancialMetrics { mean, std_dev, sharpe_ratio, max_drawdown }
}

// ============================================================================
// Main
// ============================================================================

#[tokio::main]
async fn main() -> Result<(), AnyError> {
    println!();
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║          BENCHMARK: Rust ejecutando JavaScript (deno_core)       ║");
    println!("╚══════════════════════════════════════════════════════════════════╝");
    println!();

    // ========================================================================
    // Test 1: Tiempo de inicialización del runtime
    // ========================================================================
    println!("⏱️  Test 1: Tiempo de inicialización del Runtime");
    println!("{}", "─".repeat(60));

    let iterations = 100;
    let mut times: Vec<f64> = Vec::new();

    for _ in 0..iterations {
        let start = Instant::now();
        let _runtime = create_runtime();
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    let mean = times.iter().sum::<f64>() / times.len() as f64;
    let min = times.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = times.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    
    println!("   Inicialización del Runtime V8:");
    println!("   - Mean:  {:.3} ms", mean);
    println!("   - Min:   {:.3} ms", min);
    println!("   - Max:   {:.3} ms", max);

    // ========================================================================
    // Test 2: Ejecución de JavaScript puro
    // ========================================================================
    println!();
    println!("📦 Test 2: Ejecución de código JavaScript");
    println!("{}", "─".repeat(60));

    let js_financial_code = r#"
        function calculateMetrics(prices) {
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
    "#;

    let test_sizes = [1000, 10000, 100000];
    
    for size in test_sizes {
        println!("\n   Array size: {} elementos", size);
        
        let prices = generate_prices(size);
        let prices_json = serde_json::to_string(&prices)?;
        
        // Benchmark JavaScript (via deno_core)
        let iterations = 50;
        let mut times_js: Vec<f64> = Vec::new();
        
        for _ in 0..iterations {
            let mut runtime = create_runtime();
            
            // Cargar la función
            runtime.execute_script("<setup>", js_financial_code.to_string())?;
            
            // Ejecutar con los datos
            let code = format!("calculateMetrics({})", prices_json);
            
            let start = Instant::now();
            runtime.execute_script("<bench>", code)?;
            times_js.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        
        let mean_js = times_js.iter().sum::<f64>() / times_js.len() as f64;
        println!("   JavaScript (via deno_core): {:.3} ms ({:.0} ops/sec)", mean_js, 1000.0 / mean_js);
        
        // Benchmark Rust puro
        let mut times_rust: Vec<f64> = Vec::new();
        
        for _ in 0..iterations {
            let start = Instant::now();
            let _result = calculate_metrics_rust(&prices);
            times_rust.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        
        let mean_rust = times_rust.iter().sum::<f64>() / times_rust.len() as f64;
        println!("   Rust puro:                  {:.3} ms ({:.0} ops/sec)", mean_rust, 1000.0 / mean_rust);
        
        if mean_rust > 0.0 {
            let overhead = mean_js / mean_rust;
            println!("   Overhead de V8:             {:.1}x", overhead);
        }
    }

    // ========================================================================
    // Test 3: Llamadas a operaciones de Rust desde JavaScript
    // ========================================================================
    println!();
    println!("🔄 Test 3: JavaScript llamando operaciones de Rust (ops)");
    println!("{}", "─".repeat(60));

    let js_with_ops = r#"
        // Las operaciones de Rust están disponibles en Deno.core.ops
        const { op_rust_add, op_rust_multiply, op_rust_query_user } = Deno.core.ops;
        
        function processUser(userId) {
            const user = op_rust_query_user(userId);
            const withBonus = op_rust_add(user.balance, 100);
            const final_amount = op_rust_multiply(withBonus, 1.1);
            return { user, final_amount };
        }
        
        // Ejecutar múltiples veces
        let results = [];
        for (let i = 0; i < 1000; i++) {
            results.push(processUser(i));
        }
        results.length;
    "#;

    let iterations = 100;
    let mut times: Vec<f64> = Vec::new();

    for _ in 0..iterations {
        let mut runtime = create_runtime();
        
        let start = Instant::now();
        runtime.execute_script("<ops_bench>", js_with_ops.to_string())?;
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    let mean = times.iter().sum::<f64>() / times.len() as f64;
    let ops_per_call = 1000.0; // 1000 llamadas por iteración
    let total_ops_per_sec = (ops_per_call * 1000.0) / mean;
    
    println!("\n   1000 llamadas bidireccionales por iteración:");
    println!("   - Tiempo total: {:.3} ms", mean);
    println!("   - Throughput: {:.0} ops/sec", total_ops_per_sec);

    // ========================================================================
    // Test 4: Plugin de descuentos (caso de uso real)
    // ========================================================================
    println!();
    println!("🔌 Test 4: Sistema de plugins (reglas de negocio en JS)");
    println!("{}", "─".repeat(60));

    let discount_plugin = r#"
        const CONFIG = {
            fees: { bronze: 0.035, silver: 0.03, gold: 0.025, platinum: 0.02 },
            limits: { bronze: 1000, silver: 5000, gold: 25000, platinum: 100000 }
        };

        function calculateDiscount(ctx) {
            const tierDiscounts = { bronze: 0.05, silver: 0.10, gold: 0.15, platinum: 0.20 };
            let discount = tierDiscounts[ctx.tier] || 0;
            
            if (ctx.items > 10) discount += 0.02;
            if (ctx.items > 50) discount += 0.03;
            if (ctx.amount > 1000) discount += 0.05;
            
            return ctx.amount * discount;
        }

        function processPayment(userId, amount, items) {
            const { op_rust_query_user } = Deno.core.ops;
            const user = op_rust_query_user(userId);
            
            const ctx = { tier: user.tier, amount, items };
            const discount = calculateDiscount(ctx);
            const fee = amount * CONFIG.fees[user.tier];
            const total = amount - discount + fee;
            
            return { userId, discount, fee, total, tier: user.tier };
        }

        // Procesar batch de pagos
        let payments = [];
        for (let i = 0; i < 500; i++) {
            payments.push(processPayment(i, 100 + i * 10, i % 100));
        }
        payments.length;
    "#;

    let iterations = 100;
    let mut times: Vec<f64> = Vec::new();

    for _ in 0..iterations {
        let mut runtime = create_runtime();
        
        let start = Instant::now();
        runtime.execute_script("<plugin>", discount_plugin.to_string())?;
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }

    let mean = times.iter().sum::<f64>() / times.len() as f64;
    let payments_per_sec = (500.0 * 1000.0) / mean;
    
    println!("\n   Plugin de pagos (500 transacciones por batch):");
    println!("   - Tiempo por batch: {:.3} ms", mean);
    println!("   - Throughput: {:.0} pagos/sec", payments_per_sec);

    // ========================================================================
    // Test 5: Comparación con runtime reutilizado
    // ========================================================================
    println!();
    println!("♻️  Test 5: Runtime reutilizado vs nuevo cada vez");
    println!("{}", "─".repeat(60));

    // Con runtime nuevo cada vez
    let simple_code = "1 + 1";
    let iterations = 1000;
    
    let start = Instant::now();
    for _ in 0..iterations {
        let mut runtime = create_runtime();
        runtime.execute_script("<new>", simple_code.to_string())?;
    }
    let time_new = start.elapsed().as_secs_f64() * 1000.0;
    
    // Con runtime reutilizado
    let mut runtime = create_runtime();
    let start = Instant::now();
    for _ in 0..iterations {
        runtime.execute_script("<reuse>", simple_code.to_string())?;
    }
    let time_reuse = start.elapsed().as_secs_f64() * 1000.0;
    
    println!("\n   {} ejecuciones de código simple:", iterations);
    println!("   - Runtime nuevo cada vez:  {:.1} ms ({:.0} ops/sec)", time_new, iterations as f64 * 1000.0 / time_new);
    println!("   - Runtime reutilizado:     {:.1} ms ({:.0} ops/sec)", time_reuse, iterations as f64 * 1000.0 / time_reuse);
    println!("   - Speedup reutilizando:    {:.1}x", time_new / time_reuse);

    // ========================================================================
    // Resumen
    // ========================================================================
    println!();
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║                         RESUMEN                                  ║");
    println!("╚══════════════════════════════════════════════════════════════════╝");
    println!();
    println!("   ✅ deno_core permite ejecutar JavaScript desde Rust");
    println!("   ✅ Las 'ops' permiten llamar código Rust desde JavaScript");
    println!("   ✅ V8 es muy rápido una vez inicializado");
    println!("   ✅ Reutilizar el runtime mejora significativamente el rendimiento");
    println!();
    println!("   Casos de uso ideales:");
    println!("   - Sistemas de plugins dinámicos");
    println!("   - Reglas de negocio configurables sin recompilar");
    println!("   - Scripting para usuarios avanzados");
    println!("   - Evaluación de expresiones en tiempo de ejecución");
    println!();

    Ok(())
}
