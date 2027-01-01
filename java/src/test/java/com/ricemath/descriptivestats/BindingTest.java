package com.ricemath.descriptivestats;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.Parameter;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.Callable;
import java.util.concurrent.Executors;
import java.util.regex.Pattern;

/** Plain Java tests for header coverage, oracle replay, errors and concurrent calls. */
public final class BindingTest {
    private static final Path FIXTURES = Path.of("tests/fixtures");
    private static final Map<String, double[]> SAMPLES = new HashMap<>();
    private BindingTest() { }

    private static void require(boolean condition, String message) {
        if (!condition) { throw new AssertionError(message); }
    }

    private static String camel(String name) {
        String[] parts = name.split("_");
        StringBuilder result = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) {
            result.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        }
        return result.toString();
    }

    private static String methodName(String name, boolean f32) {
        return camel(name) + (f32 && (name.equals("fisher_exact")
            || name.equals("fisher_conditional_odds_ratio")) ? "F32" : "");
    }

    private static Method method(String name, boolean f32) {
        for (Method m : Stats.class.getDeclaredMethods()) {
            String base = camel(name); boolean named = m.getName().equals(methodName(name, f32)) || (f32 && m.getName().equals(base + "F32"));
            if (!named) { continue; }
            boolean isFloat = m.getReturnType() == float.class
                || m.getReturnType() == Stats.TestResultF32.class
                || m.getReturnType() == Stats.IntervalF32.class
                || m.getReturnType().getSimpleName().endsWith("F32")
                || Arrays.asList(m.getParameterTypes()).contains(float.class)
                || m.getReturnType() == Stats.CategoricalF32.class
                || m.getReturnType() == Stats.RatioF32.class
                || Arrays.asList(m.getParameterTypes()).contains(float[].class);
            if (isFloat == f32) { return m; }
        }
        throw new AssertionError("No method for " + name + " f32=" + f32);
    }

    private static List<String[]> rows(Path path) throws Exception {
        List<String[]> rows = new ArrayList<>();
        for (String line : Files.readAllLines(path)) {
            if (!line.isBlank() && !line.startsWith("#")) { rows.add(line.split("\t")); }
        }
        return rows.subList(1, rows.size());
    }

    private static double number(String value) {
        return switch (value.toLowerCase(java.util.Locale.ROOT)) {
            case "nan" -> Double.NaN;
            case "inf", "+inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(value);
        };
    }

    private static void samples() throws Exception {
        Map<String, List<Double>> data = new HashMap<>();
        for (String[] row : rows(FIXTURES.resolve("samples.tsv"))) {
            data.computeIfAbsent(row[0], key -> new ArrayList<>()).add(number(row[2]));
        }
        data.forEach((name, values) -> SAMPLES.put(name,
            values.stream().mapToDouble(Double::doubleValue).toArray()));
        SAMPLES.put("empty", new double[0]);
    }

    private static Object array(double[] values, boolean f32) {
        if (!f32) { return values.clone(); }
        float[] floats = new float[values.length];
        for (int i = 0; i < values.length; i++) { floats[i] = (float) values[i]; }
        return floats;
    }

    private static void replay(boolean f32) throws Exception {
        String file = f32 ? "values_f32.tsv" : "values.tsv";
        int count = 0;
        for (String[] row : rows(FIXTURES.resolve(file))) {
            Method m = method(row[0], f32);
            String[] variant = row[1].split("/");
            List<double[]> slices = new ArrayList<>();
            if (!variant[0].equals("-")) {
                for (String name : variant[0].split("\\+")) { slices.add(SAMPLES.get(name)); }
            }
            int size = slices.stream().mapToInt(v -> v.length).sum();
            List<Double> options = new ArrayList<>();
            for (int i = 2; i < 7; i++) { if (!row[i].equals("-")) { options.add(number(row[i])); } }
            Object[] args = new Object[m.getParameterCount()];
            Object vector = null;
            for (int i = 0; i < args.length; i++) {
                Parameter p = m.getParameters()[i];
                String name = p.getName();
                if (name.equals("table")) {
                    long[] table = new long[4];
                    for (int j = 0; j < 4; j++) {
                        double v = options.remove(0);
                        table[j] = (long) (f32 ? (float) v : v);
                    }
                    args[i] = table;
                } else if (name.equals("order")) { args[i] = new long[size]; }
                else if (name.equals("scratch")) { args[i] = array(new double[size * size + 3 * size + 8], f32); }
                else if (name.equals("out")) { args[i] = vector = array(new double[size], f32); }
                else if (p.getType().isArray()) {
                    args[i] = array(slices.remove(0), f32);
                    if (row[0].equals("sort_values")) { vector = args[i]; }
                } else if (p.getType() == int.class) {
                    args[i] = options.remove(0).intValue() - (name.equals("kind") ? 1 : 0);
                } else if (p.getType() == float.class) { args[i] = options.remove(0).floatValue(); }
                else { args[i] = options.remove(0); }
            }
            require(options.isEmpty() && slices.isEmpty(), "Unused row inputs");
            String at = file + ": " + String.join(" ", row);
            try {
                Object result = m.invoke(null, args);
                require(row[7].equals("-"), at + " expected error");
                double actual;
                if (vector != null) {
                    actual = ((Number) java.lang.reflect.Array.get(vector, Integer.parseInt(variant[1]))).doubleValue();
                } else if (result instanceof Number n) { actual = n.doubleValue(); }
                else {
                    actual = ((Number) result.getClass().getMethod(camel(variant[1])).invoke(result)).doubleValue();
                }
                double oracle = number(row[8]);
                double bound = number(row[11]) * Math.scalb(1.0, f32 ? -23 : -52) * number(row[10]);
                require(actual == oracle || Double.isNaN(actual) && Double.isNaN(oracle)
                    || Math.abs(actual - oracle) <= bound, at + " got " + actual + " bound " + bound);
                if (!row[12].equals("-")) {
                    double reference = number(row[12]);
                    require(actual == reference || Double.isNaN(actual) && Double.isNaN(reference)
                        || Math.abs(actual - reference) <= bound + Math.abs(reference - oracle), at + " route X");
                }
            } catch (InvocationTargetException e) {
                if (!(e.getCause() instanceof StatsException error)) { throw e; }
                String expected = error.kind == StatsException.Kind.INVALID_INPUT
                    ? "InvalidInput:" + error.field : error.kind == StatsException.Kind.NO_VALUE ? "NoValue" : "other";
                require(row[7].equals(expected), at + " got " + error);
                require(!error.reason.isEmpty(), at + " missing reason");
            }
            count++;
        }
        require(count > 3000, "Missing replay rows");
        System.out.println(file + ": " + count + " rows within bounds");
    }

    private static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_descriptive_stats.h"));
        String readme = Files.readString(Path.of("java/README.md"));
        var matcher = Pattern.compile("rm_stats_(\\w+)\\(").matcher(header);
        int count = 0;
        while (matcher.find()) {
            String name = matcher.group(1);
            if (name.matches(".*_(ratio|i64)") && header.contains("rm_stats_" + name.replaceFirst("_(ratio|i64)$", "") + "(")) {
                // The number forms of this language come with their own task.
                count++;
                continue;
            }
            if (List.of("version", "error_kind", "error_kind_name").contains(name)) {
                require(Arrays.stream(Stats.class.getDeclaredMethods()).anyMatch(m -> m.getName().equals(camel(name))), name);
            } else if (List.of("describe_sample", "compare_two_groups", "compare_paired")
                    .contains(name.replaceFirst("_f32$", ""))) {
                // It gives a record of several results; the single functions that it joins are in this language.
                require(readme.contains("It gives a record of several results; the single functions that it joins are in this language."),
                    "Missing reason for " + name);
            } else if (!name.startsWith("running_") && !name.startsWith("exponential_moments_")) {
                method(name.replaceFirst("_f32$", ""), name.endsWith("_f32"));
            }
            require(readme.contains("`rm_stats_" + name + "`"), "Missing C mapping " + name);
            count++;
        }
        require(count == 340, "Unexpected declaration count " + count);
        System.out.println("Header coverage: " + count + " functions");
    }

    private static double[] list(String text) {
        return text.equals("-") ? new double[0]
            : Arrays.stream(text.split(",")).mapToDouble(BindingTest::number).toArray();
    }

    /** Replay the line-fit rows of tests/data/regression.tsv with the tolerance of tests/regression.rs. */
    private static void regression() throws Exception {
        int count = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/regression.tsv"))) {
            if (line.isBlank() || line.startsWith("#")) { continue; }
            String[] f = line.split("\t");
            double[] x = list(f[1]);
            double[] y = list(f[2]);
            Object result;
            try {
                result = switch (f[0]) {
                    case "linear_fit" -> Stats.linearFit(x, y);
                    case "linear_fit_origin" -> Stats.linearFitOrigin(x, y);
                    case "linear_fit_weighted" -> Stats.linearFitWeighted(x, y, list(f[3]));
                    case "linear_band" -> {
                        double[] aux = list(f[3]);
                        yield Stats.linearBand(x, y, aux[0], aux[1]);
                    }
                    default -> null;
                };
            } catch (StatsException error) {
                String expected = error.kind == StatsException.Kind.INVALID_INPUT
                    ? "InvalidInput:" + error.field : "NoValue";
                require(f[4].equals(expected), "regression error " + f[0] + " " + error);
                count++;
                continue;
            }
            if (result == null) { continue; }
            require(f[4].equals("-"), "regression expected error " + f[0]);
            for (String item : f[5].split(";")) {
                String[] q = item.split(":");
                double actual = ((Number) result.getClass().getMethod(camel(q[0])).invoke(result)).doubleValue();
                double bound = number(q[3]) * Math.scalb(1.0, -52) * number(q[2]);
                require(Math.abs(actual - number(q[1])) <= bound, f[0] + " " + q[0] + " got " + actual);
            }
            count++;
        }
        require(count > 20, "Missing regression rows");
        System.out.println("regression.tsv: " + count + " rows within bounds");
    }

    private static void errorsAndMutation() {
        try { Stats.mean(new double[] {Double.NaN}); throw new AssertionError("NaN accepted"); }
        catch (StatsException e) {
            require(e.kind == StatsException.Kind.INVALID_INPUT && e.field.equals("data")
                && e.getMessage().contains(e.reason) && e.set == 0, "Input detail");
        }
        try { Stats.rank(new double[] {2, 1}, 0, new long[0], new double[2]); throw new AssertionError("Short order"); }
        catch (StatsException e) { require(e.field.equals("order") && !e.reason.isBlank(), "Buffer detail"); }
        double[] data = {3, 1, 2};
        Stats.sortValues(data);
        require(Arrays.equals(data, new double[] {1, 2, 3}), "sort copyback");
        long[] order = {0, 0, 0, 99};
        double[] ranks = {0, 0, 0, 99};
        Stats.rank(new double[] {3, 1, 2}, 0, order, ranks);
        require(Arrays.equals(order, new long[] {1, 2, 0, 99}) && Arrays.equals(ranks, new double[] {3, 1, 2, 99}), "rank copyback");
        require(Stats.mean(new double[] {1, 2, 3}) == 2, "Process continues after errors");
        require(Stats.errorKind(1) == StatsException.Kind.INVALID_INPUT && !Stats.errorKindName(1).isBlank()
            && !Stats.version().isBlank(), "Fixed helpers");
        System.out.println("Errors and mutation: ok");
    }

    private static void threads() throws Exception {
        double expected = Stats.variance(SAMPLES.get("ten"), 1);
        try (var pool = Executors.newFixedThreadPool(4)) {
            List<Callable<Boolean>> jobs = new ArrayList<>();
            for (int t = 0; t < 4; t++) {
                jobs.add(() -> {
                    for (int i = 0; i < 100; i++) {
                        require(Double.doubleToLongBits(Stats.variance(SAMPLES.get("ten"), 1))
                            == Double.doubleToLongBits(expected), "Concurrent result");
                        errorsAndMutationQuiet();
                    }
                    return true;
                });
            }
            for (var job : pool.invokeAll(jobs)) { require(job.get(), "Thread failed"); }
        }
        System.out.println("Four threads: ok");
    }

    private static void errorsAndMutationQuiet() {
        try { Stats.mean(new float[0]); throw new AssertionError("empty accepted"); }
        catch (StatsException e) { require(e.field.equals("data"), "Thread error isolation"); }
    }

    /** Run the tests from the repository root.
     * @param args unused
     * @throws Exception on test failure
     */
    public static void main(String[] args) throws Exception {
        coverage();
        samples();
        replay(false);
        replay(true);
        regression();
        errorsAndMutation();
        threads();
        System.out.println("Java binding contract: ok");
    }
}
