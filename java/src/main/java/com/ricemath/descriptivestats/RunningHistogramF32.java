package com.ricemath.descriptivestats;

/** Running histogram of float values with fixed bin edges. One call adds a whole array. The state and the count buffer belong to the object. */
public final class RunningHistogramF32 extends QuantileBase {
    /** Start a histogram.
     * @param edges bin edges, strictly increasing; there is one bin less than edges
     */
    public RunningHistogramF32(double[] edges) {
        super("running_histogram", true, 8, Math.max(0, edges.length - 1));
        initHistogram(edges);
    }

    /** Add finite values; a failing value stops the call before any change.
     * @param data the values
     */
    public void pushArray(double[] data) {
        pushValues(data);
    }

    /** Add the finite values and ignore the others.
     * @param data the values
     * @return the number of values that were not finite
     */
    public long pushArraySkipping(double[] data) {
        return pushValuesSkipping(data);
    }

    /** Add the counts of another histogram with equal edges.
     * @param other the other histogram
     */
    public void merge(RunningHistogramF32 other) {
        mergeFrom(other);
    }

    /** Lower and upper edge of the bin that holds the quantile.
     * @param q the probability in [0, 1]
     * @return an array of two edges, lower first
     */
    public double[] quantileBins(double q) {
        return quantileOut("quantile_bins", q);
    }

    /** Count of each bin.
     * @return the counts
     */
    public long[] counts() {
        return countValues();
    }
}
