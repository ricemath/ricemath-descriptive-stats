/** Running statistics for values that arrive one at a time. Pure JavaScript, no I/O, no wasm call. */
import { StatsError, STATUS } from "./stats.js";

/** @param {string} input @param {string} reason @returns {StatsError} */
const invalid = (input, reason) => new StatsError(STATUS.INVALID_INPUT, "InvalidInput", input, reason);
/** @param {string} reason @returns {StatsError} */
const noValue = (reason) => new StatsError(STATUS.NO_VALUE, "NoValue", "", reason);
/** @param {string} name @param {number} v */
const finite = (name, v) => {
  if (!Number.isFinite(v)) throw invalid(name, "every value must be finite (no NaN, no infinity)");
};
const LIMIT = 2 ** 53;
/** @param {number} n */
const room = (n) => {
  if (n >= LIMIT) throw invalid("data", "has too many values for this type");
};
/** @param {number} n @param {number} min */
const need = (n, min) => {
  if (n < min) throw invalid("data", "has too few values");
};
/** @param {number} v @returns {number} */
const value = (v) => {
  if (!Number.isFinite(v)) throw noValue("the result is not a finite value of the type");
  return v;
};
/** @param {number} a @param {number} b @returns {[number, number]} */
const twoSum = (a, b) => {
  const s = a + b;
  const bb = s - a;
  return [s, (a - (s - bb)) + (b - bb)];
};

/** Count, mean, minimum, maximum and central sums of one stream. Units: data units; variance squared. */
export class RunningMoments {
  constructor() {
    this.n = 0; this.mean_ = 0; this.lo = 0; this.m2 = 0; this.m3 = 0; this.m4 = 0; this.min_ = 0; this.max_ = 0;
  }
  /** Adds one value. Throws StatsError (InvalidInput, x) for NaN or infinity; the state stays. @param {number} x */
  push(x) {
    finite("x", x);
    const n = this.n + 1;
    room(n);
    if (this.n === 0) {
      this.n = 1; this.mean_ = x; this.lo = 0; this.m2 = 0; this.m3 = 0; this.m4 = 0; this.min_ = x; this.max_ = x;
      return;
    }
    const d = (x - this.mean_) - this.lo;
    const s = d / n;
    const s2 = s * s;
    const term = d * s * (n - 1);
    const old2 = this.m2;
    const old3 = this.m3;
    this.m4 = this.m4 - 4 * s * old3 + 6 * s2 * old2 + term * s2 * (n * n - 3 * n + 3);
    this.m3 = this.m3 - 3 * s * old2 + term * s * (n - 2);
    this.m2 = old2 + term;
    const [a, e] = twoSum(this.mean_, s);
    [this.mean_, this.lo] = twoSum(a, this.lo + e);
    this.min_ = Math.min(this.min_, x);
    this.max_ = Math.max(this.max_, x);
    this.n = n;
  }
  /** Adds every value in order; all are checked first. @param {ArrayLike<number>} xs */
  pushSlice(xs) {
    for (let i = 0; i < xs.length; i++) finite("x", xs[i]);
    room(this.n + xs.length);
    for (let i = 0; i < xs.length; i++) this.push(xs[i]);
  }
  /** Joins another state into this one. @param {RunningMoments} other */
  merge(other) {
    if (other.n === 0) return;
    if (this.n === 0) { Object.assign(this, other); return; }
    const total = this.n + other.n;
    room(total);
    const na = this.n, nb = other.n;
    const delta = (other.mean_ - this.mean_) + (other.lo - this.lo);
    const p = delta * (nb / total), q = delta * (na / total);
    const p2 = p * p, q2 = q * q;
    const a2 = this.m2, a3 = this.m3, b2 = other.m2, b3 = other.m3;
    this.m4 = this.m4 + other.m4 + 4 * (q * b3 - p * a3) + 6 * (p2 * a2 + q2 * b2) + (na * p2 * p2 + nb * q2 * q2);
    this.m3 = a3 + b3 + 3 * (q * b2 - p * a2) + (nb * q2 * q - na * p2 * p);
    this.m2 = a2 + b2 + na * p2 + nb * q2;
    const [a, e] = twoSum(this.mean_, p);
    [this.mean_, this.lo] = twoSum(a, this.lo + e);
    this.min_ = Math.min(this.min_, other.min_);
    this.max_ = Math.max(this.max_, other.max_);
    this.n = total;
  }
  /** @returns {number} the number of values pushed */
  count() { return this.n; }
  /** @returns {number} the mean; InvalidInput for an empty state */
  mean() { need(this.n, 1); return value(this.mean_); }
  /** @returns {number} the sample variance (divisor n - 1) */
  variance() { need(this.n, 2); return value(this.m2 / (this.n - 1)); }
  /** @returns {number} the population variance (divisor n) */
  variancePopulation() { need(this.n, 1); return value(this.m2 / this.n); }
  /** @returns {number} the sample standard deviation */
  standardDeviation() { return Math.sqrt(this.variance()); }
  /** @returns {number} the Type A standard uncertainty of the mean */
  standardError() { return value(Math.sqrt(this.variance() / this.n)); }
  /** @param {boolean} [corrected] @returns {number} skewness g1, no unit */
  skewness(corrected = false) {
    need(this.n, corrected ? 3 : 1);
    if (this.m2 <= 0) throw noValue("zero variance");
    const n = this.n, m2 = this.m2 / n, m3 = this.m3 / n;
    const g1 = m3 / (m2 * Math.sqrt(m2));
    return value(corrected ? g1 * Math.sqrt(n * (n - 1)) / (n - 2) : g1);
  }
  /** @param {boolean} [corrected] @returns {number} excess kurtosis g2, no unit */
  kurtosis(corrected = false) {
    need(this.n, corrected ? 4 : 1);
    if (this.m2 <= 0) throw noValue("zero variance");
    const n = this.n, m2 = this.m2 / n, m4 = this.m4 / n;
    const g2 = (m4 / m2) / m2 - 3;
    return value(corrected ? ((n + 1) * g2 + 6) * (n - 1) / ((n - 2) * (n - 3)) : g2);
  }
  /** @returns {number} the smallest value pushed */
  min() { need(this.n, 1); return this.min_; }
  /** @returns {number} the largest value pushed */
  max() { need(this.n, 1); return this.max_; }
  /** Makes the state empty. */
  reset() { Object.assign(this, new RunningMoments()); }
}

/** Weighted mean and weighted variance for weights above zero. */
export class RunningWeighted {
  constructor() { this.n = 0; this.sw = 0; this.sw2 = 0; this.mean_ = 0; this.m2 = 0; }
  /** @param {number} x @param {number} w */
  push(x, w) {
    finite("x", x);
    if (!Number.isFinite(w) || w <= 0) throw invalid("w", "must be finite and above 0");
    const n = this.n + 1;
    room(n);
    const sw = this.sw + w, sw2 = this.sw2 + w * w;
    if (!Number.isFinite(sw) || !Number.isFinite(sw2)) throw noValue("the sum of weights is not a finite value");
    const d = x - this.mean_;
    const mean = this.mean_ + d * (w / sw);
    this.m2 = this.m2 + w * d * (x - mean);
    this.mean_ = mean; this.sw = sw; this.sw2 = sw2; this.n = n;
  }
  /** @param {RunningWeighted} other */
  merge(other) {
    if (other.n === 0) return;
    if (this.n === 0) { Object.assign(this, other); return; }
    const total = this.n + other.n;
    room(total);
    const sw = this.sw + other.sw;
    if (!Number.isFinite(sw)) throw noValue("the sum of weights is not a finite value");
    const delta = other.mean_ - this.mean_;
    this.m2 = this.m2 + other.m2 + delta * delta * (this.sw * (other.sw / sw));
    this.mean_ = this.mean_ + delta * (other.sw / sw);
    this.sw2 = this.sw2 + other.sw2;
    this.sw = sw; this.n = total;
  }
  /** @returns {number} */
  count() { return this.n; }
  /** @returns {number} the sum of the weights, no unit */
  sumOfWeights() { return this.sw; }
  /** @returns {number} the weighted mean */
  mean() { need(this.n, 1); return value(this.mean_); }
  /** @returns {number} sum w (x - mean)^2 / sum w, in squared data units */
  variance() { need(this.n, 1); return value(this.m2 / this.sw); }
  reset() { Object.assign(this, new RunningWeighted()); }
}

/** Covariance, correlation and the least-squares line of y on x for pairs. */
export class RunningCovariance {
  constructor() { this.n = 0; this.mx = 0; this.my = 0; this.sxx = 0; this.syy = 0; this.sxy = 0; }
  /** @param {number} x @param {number} y */
  push(x, y) {
    finite("x", x);
    finite("y", y);
    const n = this.n + 1;
    room(n);
    const dx = x - this.mx, dy = y - this.my;
    this.mx = this.mx + dx / n;
    this.my = this.my + dy / n;
    this.sxx = this.sxx + dx * (x - this.mx);
    this.syy = this.syy + dy * (y - this.my);
    this.sxy = this.sxy + dx * (y - this.my);
    this.n = n;
  }
  /** @param {RunningCovariance} other */
  merge(other) {
    if (other.n === 0) return;
    if (this.n === 0) { Object.assign(this, other); return; }
    const total = this.n + other.n;
    room(total);
    const dx = other.mx - this.mx, dy = other.my - this.my;
    const f = this.n * (other.n / total);
    this.sxx = this.sxx + other.sxx + dx * dx * f;
    this.syy = this.syy + other.syy + dy * dy * f;
    this.sxy = this.sxy + other.sxy + dx * dy * f;
    this.mx = this.mx + dx * (other.n / total);
    this.my = this.my + dy * (other.n / total);
    this.n = total;
  }
  /** @returns {number} */
  count() { return this.n; }
  /** @returns {number} the sample covariance, in unit of x times unit of y */
  covariance() { need(this.n, 2); return value(this.sxy / (this.n - 1)); }
  /** @returns {number} the Pearson correlation in [-1, 1] */
  correlation() {
    need(this.n, 2);
    if (this.sxx <= 0 || this.syy <= 0) throw noValue("a correlation needs two inputs that vary");
    return value(Math.max(Math.min(this.sxy / (Math.sqrt(this.sxx) * Math.sqrt(this.syy)), 1), -1));
  }
  /** @returns {number} the slope, in unit of y per unit of x */
  slope() {
    need(this.n, 2);
    if (this.sxx <= 0) throw noValue("a slope needs x values that vary");
    return value(this.sxy / this.sxx);
  }
  /** @returns {number} the intercept, in unit of y */
  intercept() { return value(this.my - this.slope() * this.mx); }
  reset() { Object.assign(this, new RunningCovariance()); }
}

/** Exponentially weighted mean and variance with factor alpha in (0, 1]. */
export class ExponentialMoments {
  /** @param {number} alpha */
  constructor(alpha) {
    if (!Number.isFinite(alpha) || alpha <= 0 || alpha > 1) throw invalid("alpha", "must be finite, above 0 and at most 1");
    this.alpha = alpha; this.n = 0; this.mean_ = 0; this.var_ = 0;
  }
  /** @param {number} x */
  push(x) {
    finite("x", x);
    room(this.n + 1);
    if (this.n === 0) {
      this.mean_ = x; this.var_ = 0;
    } else {
      const d = x - this.mean_;
      this.mean_ = this.mean_ + this.alpha * d;
      this.var_ = (1 - this.alpha) * (this.var_ + this.alpha * d * d);
    }
    this.n += 1;
  }
  /** @returns {number} */
  count() { return this.n; }
  /** @returns {number} */
  mean() { need(this.n, 1); return value(this.mean_); }
  /** @returns {number} */
  variance() { need(this.n, 1); return value(this.var_); }
  /** @returns {number} */
  standardDeviation() { return Math.sqrt(this.variance()); }
  reset() { this.n = 0; this.mean_ = 0; this.var_ = 0; }
}
