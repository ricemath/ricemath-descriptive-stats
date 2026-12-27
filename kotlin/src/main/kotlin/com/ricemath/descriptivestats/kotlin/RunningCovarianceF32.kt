// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.

package com.ricemath.descriptivestats.kotlin

import com.ricemath.descriptivestats.RunningCovarianceF32 as JRunningCovarianceF32

/** Start a running covariance and correlation of pairs. Call it before the first push.
 * C function: rm_stats_running_covariance_init_f32
 */
class RunningCovarianceF32() {
    internal val java: JRunningCovarianceF32 = JRunningCovarianceF32()

    /** Pearson correlation of the pairs, unitless.
     * @return the result
     * C function: rm_stats_running_covariance_correlation_f32
     */
    fun correlation(): Float =
        java.correlation()

    /** Number of pairs pushed.
     * @return the result
     * C function: rm_stats_running_covariance_count_f32
     */
    fun count(): Long =
        java.count()

    /** Sample covariance, in the product of the units of x and y.
     * @return the result
     * C function: rm_stats_running_covariance_covariance_f32
     */
    fun covariance(): Float =
        java.covariance()

    /** Least squares intercept of y on x, in the unit of y.
     * @return the result
     * C function: rm_stats_running_covariance_intercept_f32
     */
    fun intercept(): Float =
        java.intercept()

    /** Merge the state `other` into `state`.
     * @param other argument, as described on the user page
     * C function: rm_stats_running_covariance_merge_f32
     */
    fun merge(other: RunningCovarianceF32): Unit =
        java.merge(other.java)

    /** Add `x_len` pairs; the two lengths must be equal.
     * @param x argument, as described on the user page
     * @param y argument, as described on the user page
     * C function: rm_stats_running_covariance_push_array_f32
     */
    fun pushArray(x: FloatArray, y: FloatArray): Unit =
        java.pushArray(x, y)

    /** Add one pair of finite values.
     * @param x argument, as described on the user page
     * @param y argument, as described on the user page
     * C function: rm_stats_running_covariance_push_f32
     */
    fun push(x: Float, y: Float): Unit =
        java.push(x, y)

    /** Least squares slope of y on x, in the unit of y per unit of x.
     * @return the result
     * C function: rm_stats_running_covariance_slope_f32
     */
    fun slope(): Float =
        java.slope()

}
