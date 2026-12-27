// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.

package com.ricemath.descriptivestats.kotlin

import com.ricemath.descriptivestats.QuantileSketch as JQuantileSketch

/** Start a sketch.
 * @param relativeError relative error in (0, 1)
 * @param minAbs smallest absolute value above 0
 * @param length number of count cells for each sign
 * C function: rm_stats_running_sketch_init
 */
class QuantileSketch(relativeError: Double, minAbs: Double, length: Int) {
    internal val java: JQuantileSketch = JQuantileSketch(relativeError, minAbs, length)

    /** Add finite values; a failing value stops the call before any change.
     * @param data the values
     * C function: rm_stats_running_sketch_push_array
     */
    fun pushArray(data: DoubleArray): Unit =
        java.pushArray(data)

    /** Add the finite values and ignore the others.
     * @param data the values
     * @return the number of values that were not finite
     * C function: rm_stats_running_sketch_push_array
     * C function: rm_stats_running_sketch_push_array_skipping
     */
    fun pushArraySkipping(data: DoubleArray): Long =
        java.pushArraySkipping(data)

    /** Add the counts of another sketch with equal error, range and length.
     * @param other the other sketch
     * C function: rm_stats_running_sketch_merge
     */
    fun merge(other: QuantileSketch): Unit =
        java.merge(other.java)

    /** Quantile of the values.
     * @param q the probability in [0, 1]
     * @return the value, and whether the stated relative error holds for it
     * C function: rm_stats_running_sketch_quantile
     */
    fun quantile(q: Double): SketchQuantileValue =
        java.quantile(q)

}
