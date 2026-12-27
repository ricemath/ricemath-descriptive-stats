// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.

package com.ricemath.descriptivestats.kotlin

import com.ricemath.descriptivestats.RunningMoments as JRunningMoments

/** Start a running mean, variance, skewness and kurtosis. Call it before the first push.
 * C function: rm_stats_running_moments_init
 */
class RunningMoments() {
    internal val java: JRunningMoments = JRunningMoments()

    /** Number of values pushed.
     * @return the result
     * C function: rm_stats_running_moments_count
     */
    fun count(): Long =
        java.count()

    /** Excess kurtosis of the stream, unitless; `bias` 0 is biased, 1 is corrected.
     * @param bias argument, as described on the user page
     * @return the result
     * C function: rm_stats_running_moments_kurtosis
     */
    fun kurtosis(bias: Int): Double =
        java.kurtosis(bias)

    /** Largest value, in the unit of the data.
     * @return the result
     * C function: rm_stats_running_moments_max
     */
    fun max(): Double =
        java.max()

    /** Mean, in the unit of the data.
     * @return the result
     * C function: rm_stats_running_moments_mean
     */
    fun mean(): Double =
        java.mean()

    /** Merge the state `other` into `state`, as if its values had been pushed.
     * @param other argument, as described on the user page
     * C function: rm_stats_running_moments_merge
     */
    fun merge(other: RunningMoments): Unit =
        java.merge(other.java)

    /** Smallest value, in the unit of the data.
     * @return the result
     * C function: rm_stats_running_moments_min
     */
    fun min(): Double =
        java.min()

    /** Add one finite value, in the unit of the data.
     * @param x argument, as described on the user page
     * C function: rm_stats_running_moments_push
     */
    fun push(x: Double): Unit =
        java.push(x)

    /** Add `data_len` finite values in order. A failing value stops the call; earlier values stay in the state.
     * @param data argument, as described on the user page
     * C function: rm_stats_running_moments_push_array
     */
    fun pushArray(data: DoubleArray): Unit =
        java.pushArray(data)

    /** Skewness of the stream, unitless; `bias` 0 is biased, 1 is corrected.
     * @param bias argument, as described on the user page
     * @return the result
     * C function: rm_stats_running_moments_skewness
     */
    fun skewness(bias: Int): Double =
        java.skewness(bias)

    /** Sample standard deviation, in the unit of the data.
     * @return the result
     * C function: rm_stats_running_moments_standard_deviation
     */
    fun standardDeviation(): Double =
        java.standardDeviation()

    /** Standard error of the mean, in the unit of the data.
     * @return the result
     * C function: rm_stats_running_moments_standard_error
     */
    fun standardError(): Double =
        java.standardError()

    /** Sample variance (divisor n - 1), in the squared unit.
     * @return the result
     * C function: rm_stats_running_moments_variance
     */
    fun variance(): Double =
        java.variance()

    /** Population variance (divisor n), in the squared unit.
     * @return the result
     * C function: rm_stats_running_moments_variance_population
     */
    fun variancePopulation(): Double =
        java.variancePopulation()

}
