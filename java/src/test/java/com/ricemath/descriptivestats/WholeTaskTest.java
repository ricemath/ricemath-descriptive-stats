package com.ricemath.descriptivestats;

import java.io.IOException;
import java.lang.reflect.RecordComponent;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Given the plain API replay data, all fields of the three summary records agree in both precisions. */
public final class WholeTaskTest {
    private static final Pattern ARRAY = Pattern.compile("&\\[([^]]+)]");
    private static final Pattern FIELD = Pattern.compile("([a-z_0-9]+): (Some\\([^)]+\\)|[^, }]+)");

    private WholeTaskTest() { }

    private static void require(boolean condition, String message) {
        if (!condition) { throw new AssertionError(message); }
    }

    private static double[] values(String text) {
        return Arrays.stream(text.split(",")).map(String::trim).mapToDouble(Double::parseDouble).toArray();
    }

    private static float[] floats(double[] data) {
        float[] out = new float[data.length];
        for (int i = 0; i < data.length; i++) { out[i] = (float) data[i]; }
        return out;
    }

    private static String snake(String name) {
        return name.replaceAll("([a-z])([A-Z])", "$1_$2").toLowerCase(java.util.Locale.ROOT);
    }

    private static void checkRecord(Record result, String expected, double tolerance) throws ReflectiveOperationException {
        Map<String, Double> fields = new LinkedHashMap<>();
        Matcher match = FIELD.matcher(expected);
        while (match.find()) {
            String value = match.group(2);
            if (value.startsWith("Some(")) { value = value.substring(5, value.length() - 1); }
            fields.put(match.group(1), Double.parseDouble(value));
        }
        for (RecordComponent field : result.getClass().getRecordComponents()) {
            String name = snake(field.getName());
            double got = ((Number) field.getAccessor().invoke(result)).doubleValue();
            if (name.startsWith("has_")) {
                require(got == 1, name + " present");
                continue;
            }
            Double want = fields.remove(name);
            require(want != null, "unexpected field " + name);
            require(Math.abs(got - want) <= tolerance * Math.max(1, Math.abs(want)),
                name + ": " + got + " vs " + want);
        }
        require(fields.isEmpty(), "unread fields " + fields.keySet());
    }

    private static void invalid(Runnable call, String field) {
        try { call.run(); }
        catch (StatsException e) {
            require(e.kind == StatsException.Kind.INVALID_INPUT && e.field.equals(field), "error field " + field);
            return;
        }
        throw new AssertionError("expected invalid " + field);
    }

    private static void edgeCases() {
        double[] small = {1, 2};
        double[] work = {9, 9};
        Stats.SampleSummary s = Stats.describeSample(small, 0.95, work);
        require(s.hasSkewness() == 0 && Double.isNaN(s.skewness()), "small skewness");
        require(s.hasKurtosis() == 0 && Double.isNaN(s.kurtosis()), "small kurtosis");
        Stats.SampleSummaryF32 f = Stats.describeSample(new float[] {1, 2}, 0.95f, new float[2]);
        require(f.count() == 2 && f.hasSkewness() == 0 && f.hasKurtosis() == 0 && Float.isNaN(f.kurtosis()), "small float");
        Stats.SampleSummary three = Stats.describeSample(new double[] {1, 2, 4}, 0.95, new double[3]);
        require(three.hasSkewness() == 1 && three.hasKurtosis() == 0 && Double.isNaN(three.kurtosis()), "three values");
        Stats.SampleSummary constant = Stats.describeSample(new double[] {3, 3, 3, 3}, 0.95, new double[4]);
        require(constant.hasSkewness() == 0 && constant.hasKurtosis() == 0 && constant.stdError() == 0, "constant sample");
        invalid(() -> Stats.describeSample(small, 1, work), "confidence");
        invalid(() -> Stats.describeSample(small, 0.95, new double[0]), "work");
        invalid(() -> Stats.describeSample(new double[] {1, Double.NaN}, 0.95, work), "data");
        invalid(() -> Stats.describeSample(small, 0.95, new double[1]), "work");
        require(Arrays.equals(work, new double[] {1, 2}), "successful work copy");
        double[] failedWork = {9, 9};
        invalid(() -> Stats.describeSample(small, 1, failedWork), "confidence");
        require(Arrays.equals(failedWork, new double[] {9, 9}), "failure preserves work");
        invalid(() -> Stats.compareTwoGroups(small, small, 0), "confidence");
        invalid(() -> Stats.compareTwoGroups(new double[] {1}, small, 0.95), "x");
        invalid(() -> Stats.comparePaired(small, new double[] {1}, 0.95), "after");
        invalid(() -> Stats.comparePaired(small, small, Double.NaN), "confidence");
        invalid(() -> Stats.compareTwoGroups(new float[] {1}, new float[] {1, 2}, 0.95f), "x");
        invalid(() -> Stats.comparePaired(new float[] {1, 2}, new float[] {1}, 0.95f), "after");
    }

    /** Replay all three summary calls and their float overloads, then check error and optional fields.
     * @throws IOException if replay data cannot be read
     * @throws ReflectiveOperationException if a record accessor fails
     */
    public static void replay() throws IOException, ReflectiveOperationException {
        int count = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/plain_api.tsv"))) {
            String[] parts = line.split("\t", -1);
            String call = parts[0];
            String name = call.split("\\(", 2)[0];
            if (!name.equals("describe_sample") && !name.equals("compare_two_groups") && !name.equals("compare_paired")) { continue; }
            Matcher arrays = ARRAY.matcher(call);
            require(arrays.find(), "first sample");
            double[] x = values(arrays.group(1));
            double[] y = new double[0];
            int end = arrays.end();
            if (!name.equals("describe_sample")) {
                require(arrays.find(), "second sample");
                y = values(arrays.group(1));
                end = arrays.end();
            }
            double confidence = Double.parseDouble(call.substring(end + 1).split("[,)]")[0].trim());
            double[] savedX = x.clone();
            double[] savedY = y.clone();
            float[] xf = floats(x);
            float[] yf = floats(y);
            Record d = switch (name) {
                case "describe_sample" -> Stats.describeSample(x, confidence, new double[x.length]);
                case "compare_two_groups" -> Stats.compareTwoGroups(x, y, confidence);
                default -> Stats.comparePaired(x, y, confidence);
            };
            Record f = switch (name) {
                case "describe_sample" -> Stats.describeSample(xf, (float) confidence, new float[x.length]);
                case "compare_two_groups" -> Stats.compareTwoGroups(xf, yf, (float) confidence);
                default -> Stats.comparePaired(xf, yf, (float) confidence);
            };
            checkRecord(d, parts[1], 1e-10);
            checkRecord(f, parts[1], 2e-4);
            require(Arrays.equals(x, savedX) && Arrays.equals(y, savedY), "read-only double samples");
            require(Arrays.equals(xf, floats(savedX)) && Arrays.equals(yf, floats(savedY)), "read-only float samples");
            count++;
        }
        require(count == 3, "all three calls replayed");
        edgeCases();
        System.out.println("Whole sample summaries: 3 replay rows, both precisions, all fields ok");
    }
}
