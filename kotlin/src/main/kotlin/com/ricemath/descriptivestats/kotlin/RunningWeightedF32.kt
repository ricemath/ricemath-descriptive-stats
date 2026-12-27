// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.

package com.ricemath.descriptivestats.kotlin

import com.ricemath.descriptivestats.RunningWeightedF32 as JRunningWeightedF32

/** Start a running weighted mean and variance. Call it before the first push.
 * C function: rm_stats_running_weighted_init_f32
 */
class RunningWeightedF32() {
    internal val java: JRunningWeightedF32 = JRunningWeightedF32()

    /** Number of values pushed.
     * @return the result
     * C function: rm_stats_running_weighted_count_f32
     */
    fun count(): Long =
        java.count()

    /** Weighted mean, in the unit of the data.
     * @return the result
     * C function: rm_stats_running_weighted_mean_f32
     */
    fun mean(): Float =
        java.mean()

    /** Merge the state `other` into `state`.
     * @param other argument, as described on the user page
     * C function: rm_stats_running_weighted_merge_f32
     */
    fun merge(other: RunningWeightedF32): Unit =
        java.merge(other.java)

    /** Add `x_len` values with their weights; the two lengths must be equal.
     * @param x argument, as described on the user page
     * @param w argument, as described on the user page
     * C function: rm_stats_running_weighted_push_array_f32
     */
    fun pushArray(x: FloatArray, w: FloatArray): Unit =
        java.pushArray(x, w)

    /** Add one finite value with a finite weight above or equal to zero.
     * @param x argument, as described on the user page
     * @param w argument, as described on the user page
     * C function: rm_stats_running_weighted_push_f32
     */
    fun push(x: Float, w: Float): Unit =
        java.push(x, w)

    /** Sum of the weights.
     * @return the result
     * C function: rm_stats_running_weighted_sum_of_weights_f32
     */
    fun sumOfWeights(): Float =
        java.sumOfWeights()

    /** Weighted variance (weighted sum divided by the sum of weights), in the squared unit.
     * @return the result
     * C function: rm_stats_running_weighted_variance_f32
     */
    fun variance(): Float =
        java.variance()

}
