# Rust + JavaScript Benchmarks

Este repositorio contiene tres proyectos de benchmark para probar la integración bidireccional entre Rust y JavaScript/TypeScript.

## Estructura

```
rust-js-benchmarks/
├── benchmark-napi-rs/       # JS → Rust (acelerar Node.js con Rust)
├── benchmark-rustyscript/   # Rust → JS (flexibilizar Rust con JS/TS)
└── benchmark-comparison/    # Comparación general
```

## Requisitos

### Para todos los proyectos
- **Rust**: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- **Node.js**: v18+ recomendado

### Para benchmark-napi-rs
```bash
npm install -g @napi-rs/cli
```

## Ejecución rápida

### 1. Benchmark napi-rs (JS → Rust)
```bash
cd benchmark-napi-rs
npm install
npm run build:native
npm run benchmark
```

### 2. Benchmark rustyscript (Rust → JS)
```bash
cd benchmark-rustyscript
cargo run --release
```

### 3. Comparación general
```bash
cd benchmark-comparison
npm install
npm run compare
```

## Qué mide cada benchmark

| Proyecto | Dirección | Caso de uso | Métricas |
|----------|-----------|-------------|----------|
| napi-rs | JS → Rust | Cálculos financieros pesados | ops/sec, latencia |
| rustyscript | Rust → JS | Plugins dinámicos | startup time, throughput |
| comparison | Ambas | Comparación lado a lado | tabla comparativa |

## Resultados esperados

Según el blog, deberías ver mejoras de **28x-36x** al usar Rust para operaciones CPU-bound comparado con JavaScript puro.
