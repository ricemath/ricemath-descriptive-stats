// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.

package com.ricemath.descriptivestats.kotlin

import com.ricemath.descriptivestats.RunningCovariance as JRunningCovariance

/** Start a running covariance and correlation of pairs. Call it before the first push.
 * C function: rm_stats_running_covariance_init
 */
class RunningCovariance() {
    internal val java: JRunningCovariance = JRunningCovariance()

    /** Pearson correlation of the pairs, unitless.
     * @return the result
     * C function: rm_stats_running_covariance_correlation
     */
    fun correlation(): Double =
        java.correlation()

    /** Number of pairs pushed.
     * @return the result
     * C function: rm_stats_running_covariance_count
     */
    fun count(): Long =
        java.count()

    /** Sample covariance, in the product of the units of x and y.
     * @return the result
     * C function: rm_stats_running_covariance_covariance
     */
    fun covariance(): Double =
        java.covariance()

    /** Least squares intercept of y on x, in the unit of y.
     * @return the result
     * C function: rm_stats_running_covariance_intercept
     */
    fun intercept(): Double =
        java.intercept()

    /** Merge the state `other` into `state`.
     * @param other argument, as described on the user page
     * C function: rm_stats_running_covariance_merge
     */
    fun merge(other: RunningCovariance): Unit =
        java.merge(other.java)

    /** Add one pair of finite values.
     * @param x argument, as described on the user page
     * @param y argument, as described on the user page
     * C function: rm_stats_running_covariance_push
     */
    fun push(x: Double, y: Double): Unit =
        java.push(x, y)

    /** Add `x_len` pairs; the two lengths must be equal.
     * @param x argument, as described on the user page
     * @param y argument, as described on the user page
     * C function: rm_stats_running_covariance_push_array
     */
    fun pushArray(x: DoubleArray, y: DoubleArray): Unit =
        java.pushArray(x, y)

    /** Least squares slope of y on x, in the unit of y per unit of x.
     * @return the result
     * C function: rm_stats_running_covariance_slope
     */
    fun slope(): Double =
        java.slope()

}
