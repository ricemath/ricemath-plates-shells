// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.platesshells;

import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.*;

/** Native error with all fields of the caller-owned C error detail. */
public final class PlatesException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    /** Native error kinds. */
    public enum Kind {
        /** Success. */ OK,
        /** Invalid mechanical input. */ INVALID_INPUT,
        /** Null native pointer. */ NULL_POINTER,
        /** Native panic caught at the boundary. */ PANIC,
        /** Unrecognized error kind. */ UNKNOWN_ERROR,
        /** A standard deviation is negative, infinite or NaN. */ BAD_STD_DEV,
        /** The correlation matrix is not valid. */ BAD_CORRELATION,
        /** An output is unavailable. */ UNAVAILABLE;
        static Kind fromCode(int code) {
            return switch (code & 255) {
                case 0 -> OK; case 1 -> INVALID_INPUT; case 2 -> NULL_POINTER;
                case 3 -> PANIC; case 5 -> BAD_STD_DEV; case 6 -> BAD_CORRELATION; case 7 -> UNAVAILABLE; default -> UNKNOWN_ERROR;
            };
        }
    }
    /** Complete C detail. Unsigned 64-bit fields retain their raw long bits.
     * @param code encoded native error
     * @param set bit mask of populated optional fields
     * @param expected expected count
     * @param found actual count
     * @param index failing index
     * @param expectedValue expected value
     * @param foundValue actual value
     * @param field argument name
     * @param reason short explanation
     */
    public record Detail(int code, int set, long expected, long found, long index,
        double expectedValue, double foundValue, String field, String reason) implements java.io.Serializable {}
    /** Decoded native error kind. */
    private final Kind kind;
    /** Copied native detail; safe to serialize. */
    private final Detail detail;
    PlatesException(int code, MemorySegment data) {
        this(Kind.fromCode(code), new Detail(data.get(JAVA_INT, 0), data.get(JAVA_INT, 4),
            data.get(JAVA_LONG, 8), data.get(JAVA_LONG, 16), data.get(JAVA_LONG, 24),
            data.get(JAVA_DOUBLE, 32), data.get(JAVA_DOUBLE, 40),
            data.asSlice(48, 32).getString(0), data.asSlice(80, 128).getString(0)));
    }
    PlatesException(Kind kind, String field, String reason) {
        this(kind, new Detail(kind == Kind.BAD_STD_DEV ? 5 : kind == Kind.BAD_CORRELATION ? 6 : 7, 0, 0, 0, 0, 0, 0, field, reason));
    }
    private PlatesException(Kind kind, Detail detail) {
        super(kind + ": " + detail.field() + ": " + detail.reason());
        this.kind = kind;
        this.detail = detail;
    }
    /** Gets the native error kind.
     * @return error kind
     */
    public Kind kind() { return kind; }
    /** Gets all native error details.
     * @return copied detail; no native memory is retained
     */
    public Detail detail() { return detail; }
}
