/** @typedef {Record<string, (...args: any[]) => any>} Functions */
/** Generated member, real argument positions, f32 and ratio availability. */
const forms = /* CONFIG */[];
/** @param {unknown} value @returns {number} */
function ratio(value) {
  const pair = typeof value === "bigint" ? {num: value, den: 1n} : value;
  if (!pair || typeof pair !== "object" || !("num" in pair) || !("den" in pair)) throw new TypeError("use bigint or {num, den}");
  const {num, den} = pair;
  if (typeof num !== "bigint" || typeof den !== "bigint") throw new TypeError("ratio parts must be bigint");
  if (num < -(2n ** 63n) || num >= 2n ** 63n || den < -(2n ** 63n) || den >= 2n ** 63n) throw new RangeError("ratio part is outside i64");
  if (den === 0n) throw new RangeError("ratio denominator is zero");
  if (num % den === 0n) {
    const integer = num / den;
    const result = Number(integer);
    if (BigInt(result) !== integer) throw new RangeError("integer ratio is not exact in f64");
    return result;
  }
  // Divide exact integers with a 53-bit significand, rounding ties to even once.
  const sign = (num < 0n) !== (den < 0n) ? -1 : 1;
  const n = num < 0n ? -num : num, d = den < 0n ? -den : den;
  let exponent = n.toString(2).length - d.toString(2).length;
  if (exponent >= 0 ? n < (d << BigInt(exponent)) : (n << BigInt(-exponent)) < d) exponent--;
  const shift = 52 - exponent;
  const numerator = shift >= 0 ? n << BigInt(shift) : n;
  const denominator = shift >= 0 ? d : d << BigInt(-shift);
  let quotient = numerator / denominator;
  const twice = 2n * (numerator % denominator);
  if (twice > denominator || (twice === denominator && quotient % 2n !== 0n)) quotient++;
  return sign * Number(quotient) * 2 ** (exponent - 52);
}
/** @param {any} value @param {(v: any) => any} convert @returns {any} */
function map(value, convert) {
  return Array.isArray(value) || ArrayBuffer.isView(value)
    ? Array.from(/** @type {ArrayLike<any>} */ (value), v => map(v, convert)) : convert(value);
}
/** Round real fields only; counts, flags and strings retain their existing types.
 * @param {any} value @returns {any} */
function rounded(value) {
  if (typeof value === "number") return Math.fround(value);
  if (Array.isArray(value)) return value.map(rounded);
  if (value && typeof value === "object") return Object.freeze(Object.fromEntries(Object.entries(value).map(([k, v]) => [k, rounded(v)])));
  return value;
}
/** Add the generated forms without changing existing methods.
 * @param {Functions} target @param {Functions} plain @param {Functions} single
 * @param {(message: string) => never} bad */
export function installForms(target, plain, single, bad) {
  for (const [member, positions, hasSingle, hasRatio] of /** @type {Array<[string, number[], boolean, boolean]>} */ (forms)) {
    if (hasSingle) target[member + "F32"] = (...args) => rounded(single[member](...args.map((v, i) => positions.includes(i) ? map(v, Math.fround) : v)));
    if (hasRatio) target[member + "Ratio"] = (...args) => {
      try {
        const input = args.map((v, i) => positions.includes(i) ? map(v, ratio) : v);
        return plain[member](...input);
      } catch (error) {
        if (error instanceof TypeError || error instanceof RangeError) return bad(error.message);
        throw error;
      }
    };
  }
}
