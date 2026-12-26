package com.ricemath.descriptivestats;

import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import static com.ricemath.descriptivestats.Native.*;

/** Running covariance, correlation and line of pairs that arrive one at a time. The state is a C struct of 64 bytes that the object owns. */
public final class RunningCovariance {
    private final MemorySegment state = Arena.ofAuto().allocate(64, 8);

    /** Pearson correlation of the pairs, unitless.
     * @return the result
     */
    public double correlation() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_covariance_correlation", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }

    /** Number of pairs pushed.
     * @return the result
     */
    public long count() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_covariance_count", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(L, 0);
        }
    }

    /** Sample covariance, in the product of the units of x and y.
     * @return the result
     */
    public double covariance() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_covariance_covariance", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }

    /** Start a running covariance and correlation of pairs. Call it before the first push.
     */
    public RunningCovariance() {
        try (Call c = new Call()) {
            c.finish((int) Native.invoke("rm_stats_running_covariance_init", I,
                new MemoryLayout[] {P, P},
                state, c.detail));
        }
    }

    /** Least squares intercept of y on x, in the unit of y.
     * @return the result
     */
    public double intercept() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_covariance_intercept", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }

    /** Merge the state `other` into `state`.
     * @param other argument, as described on the user page
     */
    public void merge(RunningCovariance other) {
        try (Call c = new Call()) {
            c.finish((int) Native.invoke("rm_stats_running_covariance_merge", I,
                new MemoryLayout[] {P, P, P},
                state, other.state, c.detail));
        }
    }

    /** Add one pair of finite values.
     * @param x argument, as described on the user page
     * @param y argument, as described on the user page
     */
    public void push(double x, double y) {
        try (Call c = new Call()) {
            c.finish((int) Native.invoke("rm_stats_running_covariance_push", I,
                new MemoryLayout[] {P, D, D, P},
                state, x, y, c.detail));
        }
    }

    /** Add `x_len` pairs; the two lengths must be equal.
     * @param x argument, as described on the user page
     * @param y argument, as described on the user page
     */
    public void pushArray(double[] x, double[] y) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment yBuffer = c.buffer(y, false);
            c.finish((int) Native.invoke("rm_stats_running_covariance_push_array", I,
                new MemoryLayout[] {P, P, SIZE, P, SIZE, P},
                state, xBuffer, Native.size(x.length), yBuffer, Native.size(y.length), c.detail));
        }
    }

    /** Least squares slope of y on x, in the unit of y per unit of x.
     * @return the result
     */
    public double slope() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_covariance_slope", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
}
