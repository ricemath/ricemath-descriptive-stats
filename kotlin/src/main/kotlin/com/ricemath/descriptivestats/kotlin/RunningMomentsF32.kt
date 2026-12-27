// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.

package com.ricemath.descriptivestats.kotlin

import com.ricemath.descriptivestats.RunningMomentsF32 as JRunningMomentsF32

/** Start a running mean, variance, skewness and kurtosis. Call it before the first push.
 * C function: rm_stats_running_moments_init_f32
 */
class RunningMomentsF32() {
    internal val java: JRunningMomentsF32 = JRunningMomentsF32()

    /** Number of values pushed.
     * @return the result
     * C function: rm_stats_running_moments_count_f32
     */
    fun count(): Long =
        java.count()

    /** Excess kurtosis of the stream, unitless; `bias` 0 is biased, 1 is corrected.
     * @param bias argument, as described on the user page
     * @return the result
     * C function: rm_stats_running_moments_kurtosis_f32
     */
    fun kurtosis(bias: Int): Float =
        java.kurtosis(bias)

    /** Largest value, in the unit of the data.
     * @return the result
     * C function: rm_stats_running_moments_max_f32
     */
    fun max(): Float =
        java.max()

    /** Mean, in the unit of the data.
     * @return the result
     * C function: rm_stats_running_moments_mean_f32
     */
    fun mean(): Float =
        java.mean()

    /** Merge the state `other` into `state`, as if its values had been pushed.
     * @param other argument, as described on the user page
     * C function: rm_stats_running_moments_merge_f32
     */
    fun merge(other: RunningMomentsF32): Unit =
        java.merge(other.java)

    /** Smallest value, in the unit of the data.
     * @return the result
     * C function: rm_stats_running_moments_min_f32
     */
    fun min(): Float =
        java.min()

    /** Add `data_len` finite values in order. A failing value stops the call; earlier values stay in the state.
     * @param data argument, as described on the user page
     * C function: rm_stats_running_moments_push_array_f32
     */
    fun pushArray(data: FloatArray): Unit =
        java.pushArray(data)

    /** Add one finite value, in the unit of the data.
     * @param x argument, as described on the user page
     * C function: rm_stats_running_moments_push_f32
     */
    fun push(x: Float): Unit =
        java.push(x)

    /** Skewness of the stream, unitless; `bias` 0 is biased, 1 is corrected.
     * @param bias argument, as described on the user page
     * @return the result
     * C function: rm_stats_running_moments_skewness_f32
     */
    fun skewness(bias: Int): Float =
        java.skewness(bias)

    /** Sample standard deviation, in the unit of the data.
     * @return the result
     * C function: rm_stats_running_moments_standard_deviation_f32
     */
    fun standardDeviation(): Float =
        java.standardDeviation()

    /** Standard error of the mean, in the unit of the data.
     * @return the result
     * C function: rm_stats_running_moments_standard_error_f32
     */
    fun standardError(): Float =
        java.standardError()

    /** Sample variance (divisor n - 1), in the squared unit.
     * @return the result
     * C function: rm_stats_running_moments_variance_f32
     */
    fun variance(): Float =
        java.variance()

    /** Population variance (divisor n), in the squared unit.
     * @return the result
     * C function: rm_stats_running_moments_variance_population_f32
     */
    fun variancePopulation(): Float =
        java.variancePopulation()

}
