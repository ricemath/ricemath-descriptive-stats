package com.ricemath.descriptivestats;

import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import static com.ricemath.descriptivestats.Native.*;

/** Exponentially weighted mean and variance of values that arrive one at a time. The state is a C struct of 64 bytes that the object owns. */
public final class ExponentialMomentsF32 {
    private final MemorySegment state = Arena.ofAuto().allocate(64, 8);

    /** Number of values pushed.
     * @return the result
     */
    public long count() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_exponential_moments_count_f32", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(L, 0);
        }
    }

    /** Start an exponentially weighted mean and variance with the smoothing factor `alpha`, above 0 and at most 1.
     * @param alpha argument, as described on the user page
     */
    public ExponentialMomentsF32(float alpha) {
        try (Call c = new Call()) {
            c.finish((int) Native.invoke("rm_stats_exponential_moments_init_f32", I,
                new MemoryLayout[] {P, F, P},
                state, alpha, c.detail));
        }
    }

    /** Exponentially weighted mean, in the unit of the data.
     * @return the result
     */
    public float mean() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_exponential_moments_mean_f32", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }

    /** Add `data_len` finite values in order.
     * @param data argument, as described on the user page
     */
    public void pushArray(float[] data) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            c.finish((int) Native.invoke("rm_stats_exponential_moments_push_array_f32", I,
                new MemoryLayout[] {P, P, SIZE, P},
                state, dataBuffer, Native.size(data.length), c.detail));
        }
    }

    /** Add one finite value.
     * @param x argument, as described on the user page
     */
    public void push(float x) {
        try (Call c = new Call()) {
            c.finish((int) Native.invoke("rm_stats_exponential_moments_push_f32", I,
                new MemoryLayout[] {P, F, P},
                state, x, c.detail));
        }
    }

    /** Exponentially weighted standard deviation, in the unit of the data.
     * @return the result
     */
    public float standardDeviation() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_exponential_moments_standard_deviation_f32", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }

    /** Exponentially weighted variance, in the squared unit.
     * @return the result
     */
    public float variance() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_exponential_moments_variance_f32", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
}
