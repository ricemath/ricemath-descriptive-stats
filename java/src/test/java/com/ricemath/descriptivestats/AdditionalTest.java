package com.ricemath.descriptivestats;

import java.lang.reflect.Method;
import java.lang.reflect.Parameter;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/** Direct C comparisons for operations without original oracle rows, and loader tests. */
public final class AdditionalTest {
    private AdditionalTest() { }
    private static void require(boolean condition, String message) {
        if (!condition) { throw new AssertionError(message); }
    }
    private static String camel(String name) {
        StringBuilder out = new StringBuilder();
        boolean upper = false;
        for (char ch : name.toCharArray()) {
            if (ch == '_') { upper = true; }
            else { out.append(upper ? Character.toUpperCase(ch) : ch); upper = false; }
        }
        return out.toString();
    }
    private static Object data(boolean f32, double... values) {
        if (!f32) { return values; }
        float[] result = new float[values.length];
        for (int i = 0; i < values.length; i++) { result[i] = (float) values[i]; }
        return result;
    }
    private static void comparisons() throws Exception {
        Process process = new ProcessBuilder("target/java/reference").redirectError(ProcessBuilder.Redirect.INHERIT).start();
        String output = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        require(process.waitFor() == 0, "C reference failed");
        int count = 0;
        for (String row : output.lines().toList()) {
            String[] fields = row.split(" ");
            boolean f32 = fields[0].endsWith("_f32");
            String name = fields[0].replaceFirst("_f32$", "");
            String javaName = camel(name) + (f32 && name.equals("fisher_conditional_odds_ratio") ? "F32" : "");
            Method method = Arrays.stream(Stats.class.getDeclaredMethods()).filter(m -> {
                if (!m.getName().equals(javaName)) { return false; }
                return (m.getReturnType() == float.class || m.getReturnType() == Stats.TestResultF32.class
                    || m.getReturnType() == Stats.IntervalF32.class) == f32;
            }).findFirst().orElseThrow();
            List<Object> arguments = new ArrayList<>();
            for (Parameter parameter : method.getParameters()) {
                switch (parameter.getName()) {
                    case "x", "data", "sorted" -> arguments.add(data(f32, 1, 2, 3, 4));
                    case "y" -> arguments.add(data(f32, 6, 4, 3, 1));
                    case "weights" -> arguments.add(data(f32, 1, 2, 3, 4));
                    case "scratch" -> arguments.add(data(f32, new double[128]));
                    case "table" -> arguments.add(new long[] {1, 9, 11, 3});
                    case "alternative" -> arguments.add(0);
                    case "confidence", "p" -> {
                        double value = parameter.getName().equals("p") ? 0.5 : 0.95;
                        if (f32) { arguments.add((float) value); } else { arguments.add(value); }
                    }
                    default -> throw new AssertionError(parameter);
                }
            }
            Object result = method.invoke(null, arguments.toArray());
            double[] actual;
            if (result instanceof Number n) { actual = new double[] {n.doubleValue()}; }
            else {
                var components = result.getClass().getRecordComponents();
                actual = new double[components.length];
                for (int i = 0; i < actual.length; i++) {
                    actual[i] = ((Number) components[i].getAccessor().invoke(result)).doubleValue();
                }
            }
            require(actual.length == fields.length - 1, "C field count");
            for (int i = 0; i < actual.length; i++) {
                require(Double.doubleToLongBits(actual[i]) == Double.doubleToLongBits(Double.parseDouble(fields[i + 1])), row);
            }
            count++;
        }
        require(count == 22, "Expected 11 precision pairs");
        System.out.println("Additional operations: 22 direct C comparisons, identical bits");
    }
    private static void probe(String property, String environment, boolean success) throws Exception {
        probe(property, environment, success, System.getProperty("java.class.path"), "/no-such-ricemath-library");
    }
    private static void probe(String property, String environment, boolean success,
            String classpath, String libraryPath) throws Exception {
        String executable = Path.of(System.getProperty("java.home"), "bin", "java").toString();
        List<String> command = new ArrayList<>(List.of(executable, "--enable-native-access=ALL-UNNAMED"));
        command.add("-Djava.library.path=" + libraryPath);
        if (property != null) { command.add("-Dricemath.descriptive-stats.lib=" + property); }
        command.addAll(List.of("-cp", classpath, LoaderProbe.class.getName()));
        ProcessBuilder builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_DESCRIPTIVE_STATS_LIB");
        if (environment != null) { builder.environment().put("RICEMATH_DESCRIPTIVE_STATS_LIB", environment); }
        Process process = builder.start();
        String output = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        require((process.waitFor() == 0) == success, output);
        require(success ? output.contains("loader: ok") : output.contains("ricemath.descriptive-stats.lib")
            && output.contains(System.mapLibraryName("ricemath_descriptive_stats_capi")), output);
    }
    private static void packagedLoader(String library) throws Exception {
        Path jar = Path.of("target/java/loader-test.jar");
        Path classes = Path.of("target/java/classes");
        try (var output = new java.util.jar.JarOutputStream(java.nio.file.Files.newOutputStream(jar));
             var paths = java.nio.file.Files.walk(classes)) {
            for (Path file : paths.filter(p -> p.toString().endsWith(".class")).toList()) {
                output.putNextEntry(new java.util.jar.JarEntry(classes.relativize(file).toString().replace('\\', '/')));
                java.nio.file.Files.copy(file, output);
                output.closeEntry();
            }
            output.putNextEntry(new java.util.jar.JarEntry("native/" + Native.platform(System.getProperty("os.name"), System.getProperty("os.arch")) + "/" + System.mapLibraryName("ricemath_descriptive_stats_capi")));
            java.nio.file.Files.copy(Path.of(library), output);
            output.closeEntry();
        }
        probe(null, null, true, jar.toString(), "/no-such-ricemath-library");
        probe(null, null, true, System.getProperty("java.class.path"), Path.of(library).getParent().toString());
        System.out.println("Jar resource and system library path loaders: ok");
    }
    private static void userExample() throws Exception {
        String readme = java.nio.file.Files.readString(Path.of("java/README.md"));
        String source = readme.split("```java\\n", 2)[1].split("```", 2)[0];
        String expected = readme.split("```text\\n", 2)[1].split("```", 2)[0];
        Path example = Path.of("target/java/Example.java");
        java.nio.file.Files.writeString(example, source);
        String javac = Path.of(System.getProperty("java.home"), "bin", "javac").toString();
        Process compiler = new ProcessBuilder(javac, "--release", "22", "-Xlint:all", "-Werror",
            "-cp", System.getProperty("java.class.path"), "-d", "target/java/classes", example.toString())
            .inheritIO().start();
        require(compiler.waitFor() == 0, "User example compile");
        String java = Path.of(System.getProperty("java.home"), "bin", "java").toString();
        List<String> command = new ArrayList<>(List.of(java, "--enable-native-access=ALL-UNNAMED"));
        String library = System.getProperty("ricemath.descriptive-stats.lib");
        if (library != null) { command.add("-Dricemath.descriptive-stats.lib=" + library); }
        command.addAll(List.of("-cp", System.getProperty("java.class.path"), "Example"));
        Process process = new ProcessBuilder(command).redirectErrorStream(true).start();
        String actual = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        require(process.waitFor() == 0 && actual.replace("\r\n", "\n").equals(expected),
            "User example output: " + actual);
        System.out.println("User page complete example and error output: ok");
    }
    /** Run the additional comparisons and loader subprocess tests.
     * @param args unused
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        comparisons();
        userExample();
        String library = System.getProperty("ricemath.descriptive-stats.lib");
        if (library == null) {
            probe(null, null, true);
            System.out.println("Bundled jar loader: ok");
            return;
        }
        packagedLoader(library);
        probe(library, "/invalid-env-library", true);
        probe(null, library, true);
        probe("/invalid-property-library", library, true);
        probe("/invalid-property-library", null, false);
        System.out.println("Loader precedence, environment fallback and failure diagnostic: ok");
    }
}
