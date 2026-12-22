package com.ricemath.descriptivestats;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.ConcurrentHashMap;

final class Native {
    static final ValueLayout.OfInt I = ValueLayout.JAVA_INT;
    static final ValueLayout.OfLong L = ValueLayout.JAVA_LONG;
    static final ValueLayout.OfDouble D = ValueLayout.JAVA_DOUBLE;
    static final ValueLayout.OfFloat F = ValueLayout.JAVA_FLOAT;
    static final MemoryLayout P = ValueLayout.ADDRESS;
    static final MemoryLayout SIZE = Linker.nativeLinker().canonicalLayouts().get("size_t");
    private static final SymbolLookup LIB = load();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Native() { }

    // FFM native access is intentional; the descriptors follow the repository C header.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        String file = System.mapLibraryName("ricemath_descriptive_stats_capi");
        List<Throwable> failures = new ArrayList<>();
        String[] explicit = {System.getProperty("ricemath.descriptive-stats.lib"),
            System.getenv("RICEMATH_DESCRIPTIVE_STATS_LIB")};
        for (String candidate : explicit) {
            if (candidate == null || candidate.isBlank()) { continue; }
            try { return SymbolLookup.libraryLookup(Path.of(candidate), Arena.global()); }
            catch (IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
        }
        // A jar can supply /native/<mapped filename>; packaging adds that resource.
        try (InputStream input = Native.class.getResourceAsStream("/native/" + file)) {
            if (input != null) {
                Path extracted = Files.createTempFile("ricemath-stats-", "-" + file);
                extracted.toFile().deleteOnExit();
                Files.copy(input, extracted, java.nio.file.StandardCopyOption.REPLACE_EXISTING);
                return SymbolLookup.libraryLookup(extracted, Arena.global());
            }
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e); }
        try {
            System.loadLibrary("ricemath_descriptive_stats_capi");
            return SymbolLookup.loaderLookup();
        } catch (UnsatisfiedLinkError e) { failures.add(e); }
        UnsatisfiedLinkError error = new UnsatisfiedLinkError("Cannot load " + file
            + "; set -Dricemath.descriptive-stats.lib=/path/to/" + file
            + " or RICEMATH_DESCRIPTIVE_STATS_LIB");
        failures.forEach(error::addSuppressed);
        throw error;
    }

    // FFM native access is intentional; the descriptors follow the repository C header.
    @SuppressWarnings("restricted")
    static Object invoke(String name, MemoryLayout result, MemoryLayout[] params, Object... args) {
        MethodHandle handle = HANDLES.computeIfAbsent(name, key -> Linker.nativeLinker()
            .downcallHandle(LIB.find(key).orElseThrow(() -> new UnsatisfiedLinkError(key)),
                FunctionDescriptor.of(result, params)));
        try { return handle.invokeWithArguments(args); }
        catch (RuntimeException | Error e) { throw e; }
        catch (Throwable e) { throw new IllegalStateException("Native call " + name, e); }
    }

    // FFM native access is intentional; the descriptors follow the repository C header.
    @SuppressWarnings("restricted")
    static String text(String name, MemoryLayout[] params, Object... args) {
        MemorySegment result = (MemorySegment) invoke(name, P, params, args);
        return result.reinterpret(1024).getString(0);
    }

    static Number size(int length) {
        if (SIZE.byteSize() == 8) { return Long.valueOf(length); }
        return Integer.valueOf(length);
    }

    static final class Call implements AutoCloseable {
        final Arena arena = Arena.ofConfined();
        final MemorySegment detail = arena.allocate(208, 8);
        final List<Runnable> copies = new ArrayList<>();

        MemorySegment buffer(Object values, boolean mutable) {
            MemorySegment heap;
            if (values instanceof double[] v) { heap = MemorySegment.ofArray(v); }
            else if (values instanceof float[] v) { heap = MemorySegment.ofArray(v); }
            else if (values instanceof long[] v) { heap = MemorySegment.ofArray(v); }
            else { throw new IllegalArgumentException("Unsupported array"); }
            MemorySegment nativeBuffer = arena.allocate(Math.max(8, heap.byteSize()), 8);
            MemorySegment.copy(heap, 0, nativeBuffer, 0, heap.byteSize());
            if (mutable) {
                copies.add(() -> MemorySegment.copy(nativeBuffer, 0, heap, 0, heap.byteSize()));
            }
            return nativeBuffer;
        }

        MemorySegment indices(long[] values, int count) {
            MemorySegment result = arena.allocate(Math.max(1, values.length) * SIZE.byteSize(), SIZE.byteAlignment());
            copies.add(() -> {
                for (int i = 0; i < Math.min(count, values.length); i++) {
                    values[i] = SIZE.byteSize() == 8 ? result.getAtIndex(L, i)
                        : Integer.toUnsignedLong(result.getAtIndex(I, i));
                }
            });
            return result;
        }

        void finish(int status) {
            if (status != 0) { throw new StatsException(status, detail); }
            copies.forEach(Runnable::run);
        }

        @Override public void close() { arena.close(); }
    }
}
