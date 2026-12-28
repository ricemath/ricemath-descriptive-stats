// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.

package com.ricemath.descriptivestats.kotlin

import com.ricemath.descriptivestats.ExponentialMomentsF32 as JExponentialMomentsF32

/** Start an exponentially weighted mean and variance with the smoothing factor `alpha`, above 0 and at most 1.
 * @param alpha argument, as described on the user page
 * C function: rm_stats_exponential_moments_init_f32
 */
class ExponentialMomentsF32(alpha: Float) {
    internal val java: JExponentialMomentsF32 = JExponentialMomentsF32(alpha)

    /** Number of values pushed.
     * @return the result
     * C function: rm_stats_exponential_moments_count_f32
     */
    fun count(): Long =
        java.count()

    /** Exponentially weighted mean, in the unit of the data.
     * @return the result
     * C function: rm_stats_exponential_moments_mean_f32
     */
    fun mean(): Float =
        java.mean()

    /** Add `data_len` finite values in order.
     * @param data argument, as described on the user page
     * C function: rm_stats_exponential_moments_push_array_f32
     */
    fun pushArray(data: FloatArray): Unit =
        java.pushArray(data)

    /** Add one finite value.
     * @param x argument, as described on the user page
     * C function: rm_stats_exponential_moments_push_f32
     */
    fun push(x: Float): Unit =
        java.push(x)

    /** Exponentially weighted standard deviation, in the unit of the data.
     * @return the result
     * C function: rm_stats_exponential_moments_standard_deviation_f32
     */
    fun standardDeviation(): Float =
        java.standardDeviation()

    /** Exponentially weighted variance, in the squared unit.
     * @return the result
     * C function: rm_stats_exponential_moments_variance_f32
     */
    fun variance(): Float =
        java.variance()

}
