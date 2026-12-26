package com.ricemath.descriptivestats;

import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import static com.ricemath.descriptivestats.Native.*;

/** Running weighted mean and variance of values that arrive one at a time. The state is a C struct of 64 bytes that the object owns. */
public final class RunningWeightedF32 {
    private final MemorySegment state = Arena.ofAuto().allocate(64, 8);

    /** Number of values pushed.
     * @return the result
     */
    public long count() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_weighted_count_f32", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(L, 0);
        }
    }

    /** Start a running weighted mean and variance. Call it before the first push.
     */
    public RunningWeightedF32() {
        try (Call c = new Call()) {
            c.finish((int) Native.invoke("rm_stats_running_weighted_init_f32", I,
                new MemoryLayout[] {P, P},
                state, c.detail));
        }
    }

    /** Weighted mean, in the unit of the data.
     * @return the result
     */
    public float mean() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_weighted_mean_f32", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }

    /** Merge the state `other` into `state`.
     * @param other argument, as described on the user page
     */
    public void merge(RunningWeightedF32 other) {
        try (Call c = new Call()) {
            c.finish((int) Native.invoke("rm_stats_running_weighted_merge_f32", I,
                new MemoryLayout[] {P, P, P},
                state, other.state, c.detail));
        }
    }

    /** Add `x_len` values with their weights; the two lengths must be equal.
     * @param x argument, as described on the user page
     * @param w argument, as described on the user page
     */
    public void pushArray(float[] x, float[] w) {
        try (Call c = new Call()) {
            MemorySegment xBuffer = c.buffer(x, false);
            MemorySegment wBuffer = c.buffer(w, false);
            c.finish((int) Native.invoke("rm_stats_running_weighted_push_array_f32", I,
                new MemoryLayout[] {P, P, SIZE, P, SIZE, P},
                state, xBuffer, Native.size(x.length), wBuffer, Native.size(w.length), c.detail));
        }
    }

    /** Add one finite value with a finite weight above or equal to zero.
     * @param x argument, as described on the user page
     * @param w argument, as described on the user page
     */
    public void push(float x, float w) {
        try (Call c = new Call()) {
            c.finish((int) Native.invoke("rm_stats_running_weighted_push_f32", I,
                new MemoryLayout[] {P, F, F, P},
                state, x, w, c.detail));
        }
    }

    /** Sum of the weights.
     * @return the result
     */
    public float sumOfWeights() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_weighted_sum_of_weights_f32", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }

    /** Weighted variance (weighted sum divided by the sum of weights), in the squared unit.
     * @return the result
     */
    public float variance() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_weighted_variance_f32", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
}
