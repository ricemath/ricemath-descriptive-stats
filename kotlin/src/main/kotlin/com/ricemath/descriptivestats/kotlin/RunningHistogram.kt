// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.

package com.ricemath.descriptivestats.kotlin

import com.ricemath.descriptivestats.RunningHistogram as JRunningHistogram

/** Start a histogram.
 * @param edges bin edges, strictly increasing; there is one bin less than edges
 * C function: rm_stats_running_histogram_init
 */
class RunningHistogram(edges: DoubleArray) {
    internal val java: JRunningHistogram = JRunningHistogram(edges)

    /** Add finite values; a failing value stops the call before any change.
     * @param data the values
     * C function: rm_stats_running_histogram_push_array
     */
    fun pushArray(data: DoubleArray): Unit =
        java.pushArray(data)

    /** Add the finite values and ignore the others.
     * @param data the values
     * @return the number of values that were not finite
     * C function: rm_stats_running_histogram_push_array
     * C function: rm_stats_running_histogram_push_array_skipping
     */
    fun pushArraySkipping(data: DoubleArray): Long =
        java.pushArraySkipping(data)

    /** Add the counts of another histogram with equal edges.
     * @param other the other histogram
     * C function: rm_stats_running_histogram_merge
     */
    fun merge(other: RunningHistogram): Unit =
        java.merge(other.java)

    /** Lower and upper edge of the bin that holds the quantile.
     * @param q the probability in [0, 1]
     * @return an array of two edges, lower first
     * C function: rm_stats_running_histogram_quantile_bins
     */
    fun quantileBins(q: Double): DoubleArray =
        java.quantileBins(q)

    /** Count of each bin.
     * @return the counts
     */
    fun counts(): LongArray =
        java.counts()

}
