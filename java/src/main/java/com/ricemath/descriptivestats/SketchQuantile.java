package com.ricemath.descriptivestats;

/** A sketch quantile.
 * @param value the quantile value
 * @param boundHolds true when the stated relative error holds for the value
 */
public record SketchQuantile(double value, boolean boundHolds) { }
