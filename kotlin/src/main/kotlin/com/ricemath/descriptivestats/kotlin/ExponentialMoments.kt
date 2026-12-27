// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.

package com.ricemath.descriptivestats.kotlin

import com.ricemath.descriptivestats.ExponentialMoments as JExponentialMoments

/** Start an exponentially weighted mean and variance with the smoothing factor `alpha`, above 0 and at most 1.
 * @param alpha argument, as described on the user page
 * C function: rm_stats_exponential_moments_init
 */
class ExponentialMoments(alpha: Double) {
    internal val java: JExponentialMoments = JExponentialMoments(alpha)

    /** Number of values pushed.
     * @return the result
     * C function: rm_stats_exponential_moments_count
     */
    fun count(): Long =
        java.count()

    /** Exponentially weighted mean, in the unit of the data.
     * @return the result
     * C function: rm_stats_exponential_moments_mean
     */
    fun mean(): Double =
        java.mean()

    /** Add one finite value.
     * @param x argument, as described on the user page
     * C function: rm_stats_exponential_moments_push
     */
    fun push(x: Double): Unit =
        java.push(x)

    /** Add `data_len` finite values in order.
     * @param data argument, as described on the user page
     * C function: rm_stats_exponential_moments_push_array
     */
    fun pushArray(data: DoubleArray): Unit =
        java.pushArray(data)

    /** Exponentially weighted standard deviation, in the unit of the data.
     * @return the result
     * C function: rm_stats_exponential_moments_standard_deviation
     */
    fun standardDeviation(): Double =
        java.standardDeviation()

    /** Exponentially weighted variance, in the squared unit.
     * @return the result
     * C function: rm_stats_exponential_moments_variance
     */
    fun variance(): Double =
        java.variance()

}
