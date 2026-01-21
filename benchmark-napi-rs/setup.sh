#!/bin/bash

# ============================================================================
# Setup script para benchmark-napi-rs
# ============================================================================

set -e

echo ""
echo "╔══════════════════════════════════════════════════════════════════╗"
echo "║            Setup: benchmark-napi-rs (JS → Rust)                  ║"
echo "╚══════════════════════════════════════════════════════════════════╝"
echo ""

# Verificar Rust
if ! command -v rustc &> /dev/null; then
    echo "❌ Rust no está instalado"
    echo "   Instálalo con: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
fi
echo "✅ Rust: $(rustc --version)"

# Verificar Node.js
if ! command -v node &> /dev/null; then
    echo "❌ Node.js no está instalado"
    exit 1
fi
echo "✅ Node.js: $(node --version)"

# Verificar npm
if ! command -v npm &> /dev/null; then
    echo "❌ npm no está instalado"
    exit 1
fi
echo "✅ npm: $(npm --version)"

# Instalar @napi-rs/cli globalmente si no existe
if ! command -v napi &> /dev/null; then
    echo ""
    echo "📦 Instalando @napi-rs/cli..."
    npm install -g @napi-rs/cli
fi
echo "✅ napi-rs CLI instalado"

# Instalar dependencias del proyecto principal
echo ""
echo "📦 Instalando dependencias del proyecto..."
npm install

# Instalar y compilar el addon nativo
echo ""
echo "🔨 Compilando addon nativo de Rust..."
cd native
npm install
npm run build
cd ..

echo ""
echo "╔══════════════════════════════════════════════════════════════════╗"
echo "║                    ✅ Setup completado!                          ║"
echo "╚══════════════════════════════════════════════════════════════════╝"
echo ""
echo "   Ejecuta los benchmarks con:"
echo "   npm run benchmark        # Benchmark completo"
echo "   npm run benchmark:quick  # Benchmark rápido"
echo "   npm run test             # Verificar que funciona"
echo ""
