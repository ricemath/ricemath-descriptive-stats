import com.ricemath.descriptivestats.kotlin.ExponentialMoments
import com.ricemath.descriptivestats.kotlin.QuantileSketch
import com.ricemath.descriptivestats.kotlin.QuantileSketchF32
import com.ricemath.descriptivestats.kotlin.RunningCovariance
import com.ricemath.descriptivestats.kotlin.RunningHistogram
import com.ricemath.descriptivestats.kotlin.RunningHistogramF32
import com.ricemath.descriptivestats.kotlin.RunningMoments
import com.ricemath.descriptivestats.kotlin.RunningMomentsF32
import com.ricemath.descriptivestats.kotlin.RunningWeighted
import com.ricemath.descriptivestats.kotlin.StatsException
import com.ricemath.descriptivestats.kotlin.mean
import com.ricemath.descriptivestats.kotlin.ratioOfMeans
import com.ricemath.descriptivestats.kotlin.ratioOfMeansFromSummary
import com.ricemath.descriptivestats.kotlin.ratioOfMeansPaired
import java.nio.file.Files
import java.nio.file.Path
import kotlin.math.abs
import kotlin.math.ceil
import kotlin.math.max
import kotlin.math.min

private const val WRAPPERS = "kotlin/src/main/kotlin/com/ricemath/descriptivestats/kotlin"
private const val HEADER = "capi/include/ricemath_descriptive_stats.h"

private fun require(condition: Boolean, message: String) {
    if (!condition) throw AssertionError(message)
}

private fun near(got: Double, want: Double, tol: Double, floor: Double, what: String) {
    require(abs(got - want) <= tol * max(abs(want), floor), "$what: $got vs $want")
}

private fun list(text: String): DoubleArray = text.split(",").map { it.toDouble() }.toDoubleArray()

private fun rows(file: String, kind: String): List<List<String>> =
    Files.readAllLines(Path.of(file)).filter { it.startsWith("$kind\t") }.map { it.split("\t") }

private fun raises(block: () -> Unit): Boolean {
    try { block() } catch (e: StatsException) { return true }
    return false
}

private fun wrapperText(): String =
    Files.list(Path.of(WRAPPERS)).use { s -> s.sorted().map { Files.readString(it) }.toList() }
        .joinToString("\n")

private fun headerNames(): List<String> =
    Regex("""\b(rm_stats_\w+)\s*\(""").findAll(Files.readString(Path.of(HEADER)))
        .map { it.groupValues[1] }.distinct().sorted().toList()

private fun listedAsMissing(): Set<String> =
    Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv")).filter { it.isNotBlank() }
        .map { line ->
            val parts = line.split("\t")
            require(parts.size == 2 && parts[1].isNotBlank(), "tsv line needs a reason: $line")
            parts[0]
        }.toSet()

fun coverage() {
    val names = headerNames()
    require(names.isNotEmpty(), "no function name found in the C header")
    val text = wrapperText()
    val missing = listedAsMissing()
    val bare = names.filter { !Regex("C function: ${it}\\b").containsMatchIn(text) && it !in missing }
    require(bare.isEmpty(), "no Kotlin call and no line in not-in-this-package.tsv for: $bare")
    println("coverage ok: ${names.size - missing.size} called, ${missing.size} listed")
}

private fun streaming() {
    val file = "tests/data/streaming.tsv"
    for (row in rows(file, "moments")) {
        val xs = list(row[2])
        val n = row[3].toDouble()
        val one = RunningMoments()
        xs.forEach { one.push(it) }
        val left = RunningMoments()
        val right = RunningMoments()
        left.pushArray(xs.copyOfRange(0, xs.size / 2))
        right.pushArray(xs.copyOfRange(xs.size / 2, xs.size))
        left.merge(right)
        for ((m, tol) in listOf(one to 1e-12, left to 1e-13)) {
            require(m.count() == n.toLong(), "count")
            near(m.mean(), row[4].toDouble(), tol, 0.0, "mean")
            near(m.variancePopulation(), row[5].toDouble() / n, tol, 0.0, "variance_population")
            require(m.min() == row[8].toDouble() && m.max() == row[9].toDouble(), "min max")
            if (n >= 2) near(m.variance(), row[5].toDouble() / (n - 1), tol, 0.0, "variance")
        }
    }
    for (row in rows(file, "weighted")) {
        val w = RunningWeighted()
        w.pushArray(list(row[2]), list(row[3]))
        near(w.sumOfWeights(), row[4].toDouble(), 1e-13, 0.0, "sum_of_weights")
        near(w.mean(), row[5].toDouble(), 1e-13, 0.0, "weighted mean")
        near(w.variance(), row[6].toDouble() / row[4].toDouble(), 1e-12, 0.0, "weighted variance")
    }
    for (row in rows(file, "cov")) {
        val c = RunningCovariance()
        c.pushArray(list(row[2]), list(row[3]))
        near(c.slope(), row[8].toDouble() / row[6].toDouble(), 1e-12, 1.0, "slope")
        near(c.covariance(), row[8].toDouble() / (c.count() - 1), 1e-12, 1.0, "covariance")
    }
    for (row in rows(file, "ewm")) {
        val e = ExponentialMoments(alpha = row[2].toDouble())
        e.pushArray(list(row[3]))
        near(e.mean(), row[4].toDouble(), 1e-13, 1.0, "ewm mean")
    }
    val f = RunningMomentsF32()
    f.pushArray(floatArrayOf(1f, 2f, 3f, 4f))
    near(f.mean().toDouble(), 2.5, 1e-6, 0.0, "f32 mean")
}

private fun data(n: Int): DoubleArray {
    var s = 12345L
    return DoubleArray(n) {
        s = (s * 69069L + 1L) % 4294967296L
        -400.0 + 999.0 * ((s + 0.5) / 4294967296.0) + 1.0
    }
}

private fun exact(xs: DoubleArray, q: Double): Double {
    val sorted = xs.sortedArray()
    val rank = min(max(ceil(q * xs.size).toInt(), 1), xs.size)
    return sorted[rank - 1]
}

private fun edges() = DoubleArray(101) { -400.0 + 10.0 * it }

private fun quantiles() {
    val alpha = 0.01
    val xs = data(5000)
    val sk = QuantileSketch(relativeError = alpha, minAbs = 1e-3, length = 2000)
    sk.pushArray(xs)
    for (q in doubleArrayOf(0.01, 0.5, 0.95, 0.99)) {
        val got = sk.quantile(q)
        val want = exact(xs, q)
        require(got.boundHolds(), "bound $q")
        require(abs(got.value() - want) <= alpha * abs(want) * (1 + 1e-9), "sketch $q")
    }
    val h = RunningHistogram(edges())
    h.pushArray(xs)
    val bin = h.quantileBins(0.5)
    require(bin[0] <= exact(xs, 0.5) && exact(xs, 0.5) <= bin[1], "histogram quantile bin")
    val left = xs.copyOfRange(0, 1111)
    val right = xs.copyOfRange(1111, xs.size)
    val a = QuantileSketch(alpha, 1e-3, 2000)
    a.pushArray(left)
    val b = QuantileSketch(alpha, 1e-3, 2000)
    b.pushArray(right)
    a.merge(b)
    for (i in 0..20) require(a.quantile(i / 20.0) == sk.quantile(i / 20.0), "sketch merge $i")
    val ha = RunningHistogram(edges())
    ha.pushArray(left)
    val hb = RunningHistogram(edges())
    hb.pushArray(right)
    ha.merge(hb)
    require(ha.counts().contentEquals(h.counts()), "histogram merge")
    val dirty = xs.copyOfRange(0, 500) + doubleArrayOf(Double.NaN, Double.POSITIVE_INFINITY,
        Double.NEGATIVE_INFINITY, Double.NaN) + xs.copyOfRange(500, xs.size)
    val ds = QuantileSketch(alpha, 1e-3, 2000)
    require(ds.pushArraySkipping(dirty) == 4L, "sketch skipped")
    val f = QuantileSketchF32(alpha, 1e-3, 2000)
    f.pushArray(doubleArrayOf(1.0, 2.0, 3.0))
    require(abs(f.quantile(0.5).value() - 2.0) <= 0.05, "f32 sketch")
    val fh = RunningHistogramF32(doubleArrayOf(0.0, 2.0, 4.0))
    fh.pushArray(doubleArrayOf(1.0, 3.0, 3.5))
    require(fh.counts().contentEquals(longArrayOf(1, 2)), "f32 histogram")
}

private fun close(got: java.util.OptionalDouble, want: Double, scale: Double, what: String) {
    require(got.isPresent && abs(got.asDouble - want) <= 1e-9 * scale, "$what: $got vs $want")
}

private fun ratio() {
    var count = 0
    for (line in Files.readAllLines(Path.of("tests/data/ratio.tsv"))) {
        if (line.isEmpty() || line[0] == '#') continue
        val f = line.split("\t")
        val variances = if (f[3] == "welch") 1 else 0
        val confidence = f[4].toDouble()
        val r = when (f[0]) {
            "ratio_of_means_from_summary" -> {
                val a = list(f[1])
                val b = list(f[2])
                ratioOfMeansFromSummary(a[0], a[1], a[2].toLong(), b[0], b[1], b[2].toLong(),
                    variances = variances, confidence = confidence)
            }
            "ratio_of_means_paired" -> ratioOfMeansPaired(list(f[1]), list(f[2]), confidence)
            else -> ratioOfMeans(list(f[1]), list(f[2]), variances, confidence)
        }
        val kind = when (f[5]) { "bounded" -> 0; "outside" -> 1; else -> 4 }
        require(r.kind == kind, "kind ${r.kind} vs ${f[5]}")
        if (f[5] == "unlimited") {
            require(r.lowerLimit().isEmpty && r.upperLimit().isEmpty && r.upToLimit().isEmpty &&
                r.fromLimit().isEmpty, "unlimited gives no number")
            count++
            continue
        }
        val lo = f[9].toDouble()
        val hi = f[10].toDouble()
        val scale = max(max(abs(lo), abs(hi)), abs(f[6].toDouble()))
        if (f[5] == "bounded") {
            close(r.lowerLimit(), lo, scale, "lower")
            close(r.upperLimit(), hi, scale, "upper")
        } else {
            close(r.upToLimit(), lo, scale, "up_to")
            close(r.fromLimit(), hi, scale, "from")
        }
        count++
    }
    require(count > 100, "rows replayed")
}

fun replay() {
    streaming()
    quantiles()
    ratio()
    val replayed = setOf("ratioOfMeans", "ratioOfMeansFromSummary", "ratioOfMeansPaired")
    val all = Regex("""^fun (\w+)\(""", RegexOption.MULTILINE)
        .findAll(Files.readString(Path.of("$WRAPPERS/Stats.kt"))).map { it.groupValues[1] }.toSet()
    val none = (all - replayed).sorted()
    println("replay ok. No replay data in this test (the Java package tests them): ${none.size} functions")
    println("not replayed: " + none.joinToString(", "))
}

fun errors() {
    require(raises { mean(DoubleArray(0)) }, "empty data must raise")
    require(raises { RunningMoments().push(Double.NaN) }, "NaN must raise")
    require(raises { RunningMoments().mean() }, "empty mean must raise")
    require(raises { ExponentialMoments(0.0) }, "alpha 0 must raise")
    val empty = RunningHistogram(edges())
    require(raises { empty.pushArray(doubleArrayOf(1.0, Double.NaN)) }, "NaN must raise")
    require(raises { empty.quantileBins(0.5) }, "empty quantile must raise")
    require(raises { empty.quantileBins(2.0) }, "bad probability must raise")
    require(raises { RunningHistogram(doubleArrayOf(3.0, 2.0, 1.0)) }, "edges must increase")
    require(raises { QuantileSketch(2.0, 1e-3, 100) }, "bad error must raise")
    require(raises { QuantileSketch(0.01, 1e-3, 0) }, "zero length must raise")
    require(raises { empty.merge(RunningHistogram(doubleArrayOf(0.0, 1.0, 2.0))) }, "unequal edges")
}

fun page() {
    val text = Files.readString(Path.of("kotlin/README.md"))
    require("<!-- package: in preparation -->" !in text, "the page still says in preparation")
    require("<!-- functions:begin -->" in text && "<!-- functions:end -->" in text, "markers")
    val table = text.substringAfter("<!-- functions:begin -->").substringBefore("<!-- functions:end -->")
    val named = Regex("""^fun (\w+)\(""", RegexOption.MULTILINE)
        .findAll(Files.readString(Path.of("$WRAPPERS/Stats.kt"))).map { it.groupValues[1] }.toSet()
    val absent = named.filter { "| `$it` |" !in table }
    require(absent.isEmpty(), "functions with no line in the page table: $absent")
    val lacking = listedAsMissing().filter { "`$it`" !in table }
    require(lacking.isEmpty(), "functions of the C header with no line in the page table: $lacking")
    require("```kotlin" in text && "Output:" in text, "example and output")
}

fun main(args: Array<String>) {
    when (val name = args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("unknown test name: $name")
    }
    println("${args[0]} ok")
}
