package com.ricemath.descriptivestats;

import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import static com.ricemath.descriptivestats.Native.*;

/** Shared plumbing of the running histogram and the quantile sketch: the C state and the count buffers that it points to. The object keeps them alive. */
abstract class QuantileBase {
    private final String prefix;
    private final boolean single;
    private final Arena arena = Arena.ofAuto();
    private final MemorySegment state;
    private MemorySegment counts;
    private final int bins;

    /** Make the state; the C `init` call follows in the subclass.
     * @param prefix C name prefix, for example running_histogram
     * @param single true for the float form
     * @param words size of the state in 64-bit words
     * @param bins number of count cells
     */
    QuantileBase(String prefix, boolean single, int words, int bins) {
        this.prefix = prefix;
        this.single = single;
        this.bins = bins;
        this.state = arena.allocate(8L * words, 8);
    }

    private String name(String method) {
        return "rm_stats_" + prefix + "_" + method + (single ? "_f32" : "");
    }

    private ValueLayout real() {
        return single ? F : D;
    }

    private Object number(double value) {
        return single ? (Object) (float) value : (Object) value;
    }

    private MemorySegment cells(int length) {
        return arena.allocate(8L * Math.max(1, length), 8);
    }

    final void initHistogram(double[] edges) {
        MemorySegment edgeBuffer = arena.allocate((single ? 4L : 8L) * Math.max(1, edges.length), 8);
        for (int i = 0; i < edges.length; i++) {
            if (single) { edgeBuffer.setAtIndex(F, i, (float) edges[i]); } else { edgeBuffer.setAtIndex(D, i, edges[i]); }
        }
        counts = cells(bins);
        try (Call c = new Call()) {
            c.finish((int) Native.invoke(name("init"), I, new MemoryLayout[] {P, P, SIZE, P, SIZE, P},
                state, edgeBuffer, Native.size(edges.length), counts, Native.size(bins), c.detail));
        }
    }

    final void initSketch(double relativeError, double minAbs) {
        counts = cells(bins);
        MemorySegment negative = cells(bins);
        try (Call c = new Call()) {
            c.finish((int) Native.invoke(name("init"), I, new MemoryLayout[] {P, real(), real(), P, SIZE, P, SIZE, P},
                state, number(relativeError), number(minAbs), counts, Native.size(bins), negative, Native.size(bins), c.detail));
        }
    }

    final void pushValues(double[] data) {
        try (Call c = new Call()) {
            MemorySegment buffer = c.buffer(single ? (Object) toFloats(data) : data, false);
            c.finish((int) Native.invoke(name("push_array"), I, new MemoryLayout[] {P, P, SIZE, P},
                state, buffer, Native.size(data.length), c.detail));
        }
    }

    final long pushValuesSkipping(double[] data) {
        try (Call c = new Call()) {
            MemorySegment buffer = c.buffer(single ? (Object) toFloats(data) : data, false);
            MemorySegment skipped = c.arena.allocate(8, 8);
            c.finish((int) Native.invoke(name("push_array_skipping"), I, new MemoryLayout[] {P, P, SIZE, P, P},
                state, buffer, Native.size(data.length), skipped, c.detail));
            return SIZE.byteSize() == 8 ? skipped.get(L, 0) : Integer.toUnsignedLong(skipped.get(I, 0));
        }
    }

    final void mergeFrom(QuantileBase other) {
        try (Call c = new Call()) {
            c.finish((int) Native.invoke(name("merge"), I, new MemoryLayout[] {P, P, P}, state, other.state, c.detail));
        }
    }

    final double[] quantileOut(String method, double q) {
        try (Call c = new Call()) {
            MemorySegment out = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke(name(method), I, new MemoryLayout[] {P, real(), P, P}, state, number(q), out, c.detail));
            if (method.equals("quantile_bins")) {
                return single ? new double[] {out.get(F, 0), out.get(F, 4)} : new double[] {out.get(D, 0), out.get(D, 8)};
            }
            return single ? new double[] {out.get(F, 0), out.get(I, 4)} : new double[] {out.get(D, 0), out.get(I, 8)};
        }
    }

    final long[] countValues() {
        long[] result = new long[bins];
        for (int i = 0; i < bins; i++) { result[i] = counts.getAtIndex(L, i); }
        return result;
    }

    private static float[] toFloats(double[] data) {
        float[] out = new float[data.length];
        for (int i = 0; i < data.length; i++) { out[i] = (float) data[i]; }
        return out;
    }
}
