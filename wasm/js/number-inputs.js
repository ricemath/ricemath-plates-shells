/** Checked input conversions shared by the generated number forms. */

/** @param {unknown} value @returns {bigint} */
const integer = value => {
  if (typeof value !== 'bigint' || value < -(1n << 63n) || value >= (1n << 63n)) {
    throw new RangeError('expected a signed 64-bit bigint');
  }
  return value;
};

/** Convert a signed 64-bit ratio, rounding once to nearest with ties to even.
 * Integral values must be exactly representable, including ratios that reduce to integers.
 * @param {unknown} value @param {boolean} integerOnly @returns {number}
 */
export function ratioNumber(value, integerOnly) {
  let num, den;
  if (typeof value === 'bigint') {
    num = integer(value); den = 1n;
  } else {
    if (integerOnly || typeof value !== 'object' || value === null) {
      throw new TypeError('expected a bigint or {num, den} with bigint parts');
    }
    const pair = /** @type {{num?: unknown, den?: unknown}} */ (value);
    num = integer(pair.num); den = integer(pair.den);
  }
  if (den === 0n) throw new RangeError('denominator must not be zero');
  const negative = (num < 0n) !== (den < 0n);
  num = num < 0n ? -num : num;
  den = den < 0n ? -den : den;
  if (num % den === 0n) {
    const whole = num / den;
    const result = Number(whole);
    if (BigInt(result) !== whole) throw new RangeError('integer is not exactly representable as a number');
    return negative ? -result : result;
  }
  // Signed 64-bit parts bound the exponent to [-63, 63]; no subnormal is possible.
  let exponent = num.toString(2).length - den.toString(2).length;
  if (exponent >= 0 ? num < (den << BigInt(exponent)) : (num << BigInt(-exponent)) < den) exponent--;
  const shift = 52 - exponent;
  const numerator = shift >= 0 ? num << BigInt(shift) : num;
  const denominator = shift >= 0 ? den : den << BigInt(-shift);
  let significand = numerator / denominator;
  const remainder = numerator % denominator;
  if (2n * remainder > denominator || (2n * remainder === denominator && significand % 2n !== 0n)) significand++;
  const result = Number(significand) * 2 ** (exponent - 52);
  return negative ? -result : result;
}

/** @param {unknown} value @returns {number} */
export function singleNumber(value) {
  if (typeof value !== 'number') throw new TypeError('expected a number');
  const result = Math.fround(value);
  if (!Number.isFinite(result)) throw new RangeError('value is outside the finite f32 range');
  return result;
}
