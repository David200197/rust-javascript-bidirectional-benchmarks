/**
 * Plugin de ejemplo para el sistema de pagos
 * Este archivo demuestra cómo escribir plugins en TypeScript
 * que serán ejecutados desde Rust
 */

// Configuración del plugin
export const CONFIG = {
  name: "payment-processor",
  version: "1.0.0",
  fees: {
    bronze: 0.035,
    silver: 0.03,
    gold: 0.025,
    platinum: 0.02,
  },
  taxRate: 0.08,
  limits: {
    bronze: 1000,
    silver: 5000,
    gold: 25000,
    platinum: 100000,
  },
};

// Tipos
export type UserTier = "bronze" | "silver" | "gold" | "platinum";

export interface PaymentRequest {
  userId: number;
  amount: number;
  currency: string;
  tier: UserTier;
}

export interface PaymentResult {
  success: boolean;
  message: string;
  total?: number;
  fee?: number;
  tax?: number;
}

// Validaciones
export function validatePayment(req: PaymentRequest): { valid: boolean; error?: string } {
  if (req.amount <= 0) {
    return { valid: false, error: "El monto debe ser positivo" };
  }

  const limit = CONFIG.limits[req.tier];
  if (req.amount > limit) {
    return { valid: false, error: `Excede el límite de $${limit} para nivel ${req.tier}` };
  }

  const validCurrencies = ["USD", "EUR", "MXN"];
  if (!validCurrencies.includes(req.currency)) {
    return { valid: false, error: `Moneda no soportada: ${req.currency}` };
  }

  return { valid: true };
}

// Cálculos
export function calculateFee(amount: number, tier: UserTier): number {
  const feeRate = CONFIG.fees[tier];
  return amount * feeRate;
}

export function calculateTax(amount: number): number {
  return amount * CONFIG.taxRate;
}

export function calculateTotal(amount: number, tier: UserTier): number {
  const fee = calculateFee(amount, tier);
  const tax = calculateTax(amount);
  return amount + fee + tax;
}

// Función principal de procesamiento
export function processPayment(req: PaymentRequest): PaymentResult {
  // Validar
  const validation = validatePayment(req);
  if (!validation.valid) {
    return {
      success: false,
      message: validation.error || "Error de validación",
    };
  }

  // Calcular
  const fee = calculateFee(req.amount, req.tier);
  const tax = calculateTax(req.amount);
  const total = req.amount + fee + tax;

  return {
    success: true,
    message: `Pago procesado exitosamente`,
    total: parseFloat(total.toFixed(2)),
    fee: parseFloat(fee.toFixed(2)),
    tax: parseFloat(tax.toFixed(2)),
  };
}

// Función para aplicar descuentos
export function applyDiscount(
  amount: number,
  discountCode: string
): { discounted: number; savings: number } {
  const discounts: Record<string, number> = {
    SAVE10: 0.1,
    SAVE20: 0.2,
    VIP50: 0.5,
    WELCOME: 0.15,
  };

  const discountRate = discounts[discountCode.toUpperCase()] || 0;
  const savings = amount * discountRate;

  return {
    discounted: amount - savings,
    savings,
  };
}
