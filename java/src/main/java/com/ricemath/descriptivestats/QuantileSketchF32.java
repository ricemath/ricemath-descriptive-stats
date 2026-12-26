package com.ricemath.descriptivestats;

/** Running quantile sketch of float values with a stated relative error. One call adds a whole array. The state and the count buffers belong to the object. */
public final class QuantileSketchF32 extends QuantileBase {
    /** Start a sketch.
     * @param relativeError relative error in (0, 1)
     * @param minAbs smallest absolute value above 0
     * @param length number of count cells for each sign
     */
    public QuantileSketchF32(double relativeError, double minAbs, int length) {
        super("running_sketch", true, 16, Math.max(0, length));
        initSketch(relativeError, minAbs);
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

    /** Add the counts of another sketch with equal error, range and length.
     * @param other the other sketch
     */
    public void merge(QuantileSketchF32 other) {
        mergeFrom(other);
    }

    /** Quantile of the values.
     * @param q the probability in [0, 1]
     * @return the value, and whether the stated relative error holds for it
     */
    public SketchQuantile quantile(double q) {
        double[] out = quantileOut("quantile", q);
        return new SketchQuantile(out[0], out[1] != 0.0);
    }
}
