package com.ricemath.descriptivestats;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** A native error, copied from caller-owned detail before its arena closes. */
public final class StatsException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    /** Error categories from the C ABI. */
    public enum Kind {
        /** Success (used by the error classification helpers). */
        OK,
        /** An input violates a rule. */
        INVALID_INPUT,
        /** Valid input has no result. */
        NO_VALUE,
        /** A required pointer was null. */
        NULL_POINTER,
        /** The native boundary caught a panic. */
        PANIC,
        /** An unknown category. */
        UNKNOWN_ERROR
    }
    /** Encoded error detail code. */
    public final int code;
    /** Presence bits: expected, found, index, expectedValue, foundValue. */
    public final int set;
    /** The error category. */
    public final Kind kind;
    /** Expected count, valid when set bit 0 is present; unsigned long bits. */
    public final long expected;
    /** Actual count, valid when set bit 1 is present; unsigned long bits. */
    public final long found;
    /** Index, valid when set bit 2 is present; unsigned long bits. */
    public final long index;
    /** Expected value, valid when set bit 3 is present. */
    public final double expectedValue;
    /** Actual value, valid when set bit 4 is present. */
    public final double foundValue;
    /** Argument name. */
    public final String field;
    /** Explanation of the error. */
    public final String reason;

    static Kind classify(int code) {
        int kind = code & 255;
        return kind < Kind.values().length ? Kind.values()[kind] : Kind.UNKNOWN_ERROR;
    }

    StatsException(int status, MemorySegment detail) {
        super(classify(status) + ": " + detail.asSlice(48, 32).getString(0)
            + ": " + detail.asSlice(80, 128).getString(0));
        code = detail.get(ValueLayout.JAVA_INT, 0);
        set = detail.get(ValueLayout.JAVA_INT, 4);
        kind = classify(status);
        expected = detail.get(ValueLayout.JAVA_LONG, 8);
        found = detail.get(ValueLayout.JAVA_LONG, 16);
        index = detail.get(ValueLayout.JAVA_LONG, 24);
        expectedValue = detail.get(ValueLayout.JAVA_DOUBLE, 32);
        foundValue = detail.get(ValueLayout.JAVA_DOUBLE, 40);
        field = detail.asSlice(48, 32).getString(0);
        reason = detail.asSlice(80, 128).getString(0);
    }
}
