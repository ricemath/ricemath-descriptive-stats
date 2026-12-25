/** Running statistics for values that arrive one at a time. Errors are StatsError. */
export class RunningMoments {
  push(x: number): void;
  pushSlice(xs: ArrayLike<number>): void;
  merge(other: RunningMoments): void;
  count(): number;
  mean(): number;
  variance(): number;
  variancePopulation(): number;
  standardDeviation(): number;
  standardError(): number;
  skewness(corrected?: boolean): number;
  kurtosis(corrected?: boolean): number;
  min(): number;
  max(): number;
  reset(): void;
}
export class RunningWeighted {
  push(x: number, w: number): void;
  merge(other: RunningWeighted): void;
  count(): number;
  sumOfWeights(): number;
  mean(): number;
  variance(): number;
  reset(): void;
}
export class RunningCovariance {
  push(x: number, y: number): void;
  merge(other: RunningCovariance): void;
  count(): number;
  covariance(): number;
  correlation(): number;
  slope(): number;
  intercept(): number;
  reset(): void;
}
export class ExponentialMoments {
  constructor(alpha: number);
  push(x: number): void;
  count(): number;
  mean(): number;
  variance(): number;
  standardDeviation(): number;
  reset(): void;
}
export class RunningHistogram {
  constructor(edges: ArrayLike<number>);
  push(x: number): void;
  pushSlice(xs: ArrayLike<number>): void;
  pushSliceSkipping(xs: ArrayLike<number>): number;
  merge(other: RunningHistogram): void;
  count(): number;
  below(): number;
  above(): number;
  counts(): number[];
  density(): number[];
  quantileBins(q: number): [number, number];
  reset(): void;
}
export class QuantileSketch {
  constructor(relativeError: number, minAbs: number, bins: number);
  push(x: number): void;
  pushSlice(xs: ArrayLike<number>): void;
  pushSliceSkipping(xs: ArrayLike<number>): number;
  merge(other: QuantileSketch): void;
  count(): number;
  relativeError(): number;
  coveredRange(): [number, number];
  outsideCount(): number;
  quantile(q: number): { value: number; boundHolds: boolean };
  reset(): void;
}
