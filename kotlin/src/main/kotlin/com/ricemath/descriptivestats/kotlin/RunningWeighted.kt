// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.

package com.ricemath.descriptivestats.kotlin

import com.ricemath.descriptivestats.RunningWeighted as JRunningWeighted

/** Start a running weighted mean and variance. Call it before the first push.
 * C function: rm_stats_running_weighted_init
 */
class RunningWeighted() {
    internal val java: JRunningWeighted = JRunningWeighted()

    /** Number of values pushed.
     * @return the result
     * C function: rm_stats_running_weighted_count
     */
    fun count(): Long =
        java.count()

    /** Weighted mean, in the unit of the data.
     * @return the result
     * C function: rm_stats_running_weighted_mean
     */
    fun mean(): Double =
        java.mean()

    /** Merge the state `other` into `state`.
     * @param other argument, as described on the user page
     * C function: rm_stats_running_weighted_merge
     */
    fun merge(other: RunningWeighted): Unit =
        java.merge(other.java)

    /** Add one finite value with a finite weight above or equal to zero.
     * @param x argument, as described on the user page
     * @param w argument, as described on the user page
     * C function: rm_stats_running_weighted_push
     */
    fun push(x: Double, w: Double): Unit =
        java.push(x, w)

    /** Add `x_len` values with their weights; the two lengths must be equal.
     * @param x argument, as described on the user page
     * @param w argument, as described on the user page
     * C function: rm_stats_running_weighted_push_array
     */
    fun pushArray(x: DoubleArray, w: DoubleArray): Unit =
        java.pushArray(x, w)

    /** Sum of the weights.
     * @return the result
     * C function: rm_stats_running_weighted_sum_of_weights
     */
    fun sumOfWeights(): Double =
        java.sumOfWeights()

    /** Weighted variance (weighted sum divided by the sum of weights), in the squared unit.
     * @return the result
     * C function: rm_stats_running_weighted_variance
     */
    fun variance(): Double =
        java.variance()

}
