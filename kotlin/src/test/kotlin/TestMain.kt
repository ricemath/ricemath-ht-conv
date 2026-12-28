import com.ricemath.htconv.kotlin.ErrorKind
import com.ricemath.htconv.kotlin.Estimate
import com.ricemath.htconv.kotlin.EstimateF32
import com.ricemath.htconv.kotlin.HtConvException
import com.ricemath.htconv.kotlin.colburnNusselt
import com.ricemath.htconv.kotlin.colburnNusseltPropagate
import com.ricemath.htconv.kotlin.errorKind
import com.ricemath.htconv.kotlin.errorKindName
import com.ricemath.htconv.kotlin.measured
import com.ricemath.htconv.kotlin.version
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.nio.file.Files
import java.nio.file.Path

/** Test programs of the Kotlin package: coverage, replay, errors and page. */

private val wrapperFile = Path.of("kotlin/src/main/kotlin/com/ricemath/htconv/kotlin/Convection.kt")
private val convection: Class<*> = Class.forName("com.ricemath.htconv.kotlin.ConvectionKt")
private val exercised = HashSet<String>()

private fun fail(text: String): Nothing = throw AssertionError(text)

private fun camel(name: String): String {
    val parts = name.split("_")
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercaseChar) }
}

private fun scale(f32: Boolean): Double = Math.scalb(1.0, if (f32) -23 else -52)

private fun methodsOf(name: String, f32: Boolean): Method =
    convection.methods.first {
        it.name == name && it.returnType == (if (f32) EstimateF32::class.java else Estimate::class.java)
    }

private fun valueOf(result: Any?): Double = when (result) {
    is Estimate -> result.value
    is EstimateF32 -> result.value.toDouble()
    else -> fail("not an estimate: $result")
}

private fun rangeOf(result: Any?): Int = when (result) {
    is Estimate -> result.outOfRange
    is EstimateF32 -> result.outOfRange
    else -> fail("not an estimate: $result")
}

private fun invoke(method: Method, args: Array<Any>): Any? {
    exercised.add(method.name)
    return method.invoke(null, *args)
}

private fun headerNames(): List<String> {
    val names = ArrayList<String>()
    for (file in listOf("ricemath_htconv.h", "ricemath_ht_conv_uncertain.h", "ricemath_ht_conv_uncertain_calls.h")) {
        val text = Files.readString(Path.of("capi/include", file))
        Regex("""\b(rm_(?:ht_conv|htconv)_\w+)\(""").findAll(text).forEach { names.add(it.groupValues[1]) }
    }
    return names.distinct().sorted()
}

private fun signatures(source: String, name: String): List<String> =
    Regex("""(?m)^fun $name\(([^)]*)\)""").findAll(source).map { it.groupValues[1] }.toList()

private fun expectedCall(cName: String): Triple<String, String, Boolean>? {
    if (cName.startsWith("rm_htconv_")) {
        val f32 = cName.endsWith("_f32")
        val base = cName.removePrefix("rm_htconv_").removeSuffix("_f32")
        val extra = if (f32 && base == "zukauskas_row_correction") "F32" else ""
        return Triple(camel(base) + extra, "plain", f32)
    }
    val base = cName.removePrefix("rm_ht_conv_")
    return when {
        base.endsWith("_f32_u") || base.endsWith("_f32_propagate") -> null
        base.endsWith("_propagate") -> Triple(camel(base.removeSuffix("_propagate")) + "Propagate", "propagate", false)
        base.endsWith("_u") -> Triple(camel(base.removeSuffix("_u")), "measured", false)
        else -> null
    }
}

private fun wrapped(source: String, cName: String): Boolean {
    val (name, form, f32) = expectedCall(cName) ?: return false
    if (!source.contains("HtConv.$name(")) return false
    val found = signatures(source, name)
    return when {
        form == "measured" -> found.any { it.contains("Measured") }
        f32 -> found.any { it.contains("Float") || it.isEmpty() || name.endsWith("F32") }
        else -> found.isNotEmpty()
    }
}

private fun coverage() {
    val names = headerNames()
    if (names.isEmpty()) fail("no function name was found in the C headers")
    val source = Files.readString(wrapperFile)
    val absent = Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv"))
        .filter { it.isNotBlank() }.associate { it.substringBefore('\t') to it.substringAfter('\t') }
    val missing = names.filter { !wrapped(source, it) && it !in absent }
    if (missing.isNotEmpty()) fail("no Kotlin call and no line in not-in-this-package.tsv for: $missing")
    val stale = absent.keys.filter { it !in names }
    if (stale.isNotEmpty()) fail("not-in-this-package.tsv names a function that is not in the headers: $stale")
    if (absent.values.any { it.isBlank() }) fail("a line of not-in-this-package.tsv has no reason")
    println("Kotlin header coverage: ${names.size - absent.size} wrapped, ${absent.size} with a reason")
}

private fun replayValues(f32: Boolean) {
    var count = 0
    val file = Path.of("tests/fixtures/values" + (if (f32) "_f32" else "") + ".tsv")
    for (line in Files.readAllLines(file)) {
        if (line.startsWith("#") || line.startsWith("function")) continue
        val row = line.split("\t")
        val name = camel(row[0]) + (if (f32 && row[0] == "zukauskas_row_correction") "F32" else "")
        val method = methodsOf(name, f32)
        var numeric = 2
        val args = Array<Any>(method.parameterCount) { i ->
            val type = method.parameterTypes[i]
            when {
                type == Int::class.javaPrimitiveType && row[0] == "zukauskas_row_correction" && i == 1 ->
                    Integer.parseUnsignedInt(row[1].split("/")[1])
                type == Int::class.javaPrimitiveType ->
                    if (row[1].startsWith("staggered") || row[1] == "from_fluid") 1 else 0
                else -> {
                    val v = row[numeric++].replace("inf", "Infinity").replace("nan", "NaN").toDouble()
                    if (type == Float::class.javaPrimitiveType) v.toFloat() else v
                }
            }
        }
        try {
            val result = invoke(method, args)
            if (row[7] != "-") fail("expected ${row[7]}")
            val value = valueOf(result)
            val oracle = row[8].toDouble()
            val tolerance = row[11].toDouble() * scale(f32) * row[10].toDouble()
            if (!(Math.abs(value - oracle) <= tolerance)) fail("${row[0]} value $value oracle $oracle")
            val ranges = listOf("in", "re", "pr", "ra", "re_c", "viscosity_ratio", "h_over_l", "st_over_sl", "pe", "gz")
            val range = rangeOf(result)
            if (row[12] != (if (range < ranges.size) ranges[range] else "other")) fail("${row[0]} range $range")
            if (row[13] != "-" && !(Math.abs(value - row[13].toDouble()) <=
                    tolerance + Math.abs(row[13].toDouble() - oracle))) fail("route X ${row[0]}")
        } catch (wrapped: InvocationTargetException) {
            val e = wrapped.cause as? HtConvException ?: throw wrapped
            if (row[7] == "NoValue") {
                if (e.kind != ErrorKind.NO_VALUE) fail(e.toString())
            } else if (!row[7].startsWith("InvalidInput:") || e.kind != ErrorKind.INVALID_INPUT ||
                e.field != row[7].removePrefix("InvalidInput:")) fail(e.toString())
        }
        count++
    }
    if (count < 4000) fail("incomplete replay $count")
    println("Kotlin ${if (f32) "f32" else "f64"} replay: $count rows")
}

private fun finReplay(f32: Boolean) {
    var count = 0
    for (file in listOf("fin.tsv", "annular_fin.tsv")) {
        val annular = file.startsWith("annular")
        for (line in Files.readAllLines(Path.of("tests/data/fin/$file"))) {
            if (line.startsWith("#") || line.startsWith("function") || line.startsWith("inner_mr")) continue
            val row = line.split("\t")
            val method = methodsOf(camel(if (annular) "annular_fin_efficiency_convective_tip" else row[0]), f32)
            val values = Array<Any>(method.parameterCount) { i ->
                val v = row[i + (if (annular) 0 else 1)].toDouble()
                if (f32) v.toFloat() else v
            }
            val actual = valueOf(invoke(method, values))
            val oracle = row[if (annular) 3 else 4].toDouble()
            val tol = if (annular) (if (f32) 4e-6 else 2e-11) else row[5].toDouble() * scale(f32)
            if (!(Math.abs(actual - oracle) <= tol * Math.abs(oracle))) fail(line)
            values[0] = if (f32) -1.0f else -1.0
            try {
                invoke(method, values)
                fail("missing fin error")
            } catch (wrapped: InvocationTargetException) {
                val e = wrapped.cause as? HtConvException ?: throw wrapped
                if (e.code != 257) fail(e.toString())
            }
            count++
        }
    }
    if (count < 110) fail("incomplete fin replay")
    println("Kotlin fin ${if (f32) "f32" else "f64"} references: $count")
}

private fun phaseReplay(f32: Boolean) {
    val eleven = IntArray(11) { it }
    val picks = HashMap<String, IntArray>()
    picks["rohsenow_heat_flux"] = eleven
    picks["rohsenow_excess_temperature"] = eleven
    picks["zuber_critical_heat_flux"] = eleven.copyOf(9)
    for (f in listOf("nusselt_film_thickness", "nusselt_film_local_coefficient", "nusselt_film_condensation_plate")) {
        picks[f] = eleven.copyOf(10)
    }
    picks["condensate_flow_per_width"] = intArrayOf(8, 9, 10, 5)
    picks["film_reynolds_number"] = intArrayOf(8, 2)
    picks["inclined_plate_gravity"] = intArrayOf(7, 8)
    picks["zuber_large_plate_constant"] = intArrayOf()
    var count = 0
    for (line in Files.readAllLines(Path.of("tests/data/phase_change/phase_change.tsv"))) {
        if (line.startsWith("#") || line.startsWith("function")) continue
        val row = line.split("\t")
        val pick = picks.getValue(row[0])
        val actual: Double
        if (row[0] == "zuber_large_plate_constant") {
            actual = if (f32) com.ricemath.htconv.kotlin.zuberLargePlateConstantF32().toDouble()
            else com.ricemath.htconv.kotlin.zuberLargePlateConstant()
            exercised.add(if (f32) "zuberLargePlateConstantF32" else "zuberLargePlateConstant")
        } else {
            val method = methodsOf(camel(row[0]), f32)
            val args = Array<Any>(pick.size) { i ->
                val v = row[1 + pick[i]].toDouble()
                if (f32) v.toFloat() else v
            }
            actual = valueOf(invoke(method, args))
        }
        val oracle = row[12].toDouble()
        val tolerance = row[13].toDouble() * scale(f32)
        if (!(Math.abs(actual - oracle) <= tolerance * Math.abs(oracle))) fail(line)
        count++
    }
    if (count < 90) fail("incomplete phase change replay")
    println("Kotlin phase change ${if (f32) "f32" else "f64"} references: $count")
}

private fun wrapperNames(): Set<String> {
    val source = Files.readString(wrapperFile)
    return Regex("""(?m)^fun (\w+)\(""").findAll(source).map { it.groupValues[1] }.toSet()
}

private fun replay() {
    for (f32 in listOf(false, true)) {
        replayValues(f32)
        finReplay(f32)
        phaseReplay(f32)
    }
    val missing = wrapperNames().filter { it !in exercised && !it.endsWith("Propagate") }.sorted()
    for (name in missing) {
        println("no replay data: $name: the replay files hold no row for it")
    }
}

private fun expectFail(kind: ErrorKind, action: () -> Unit) {
    try {
        action()
    } catch (e: HtConvException) {
        if (e.kind != kind) fail("kind ${e.kind}, expected $kind")
        return
    }
    fail("the call did not fail")
}

private fun errors() {
    try {
        colburnNusselt(re = -1.0, pr = 0.7)
        fail("missing error")
    } catch (e: HtConvException) {
        if (e.kind != ErrorKind.INVALID_INPUT || e.code != 257 || e.field != "re" ||
            e.reason != "must be finite and greater than 0" || !e.message!!.contains("INVALID_INPUT")) fail(e.toString())
    }
    if (version().isBlank() || errorKind(257) != ErrorKind.INVALID_INPUT || errorKindName(257) != "invalid_input") {
        fail("metadata")
    }
    val plain = colburnNusselt(re = 5e4, pr = 5.0)
    val spread = colburnNusselt(re = measured(5e4, 2500.0), pr = measured(5.0, 0.25))
    if (plain.value.toRawBits() != spread.value.toRawBits()) fail("nominal value differs")
    val gradient = spread.gradient ?: fail("no gradient")
    val expected = Math.hypot(gradient[0] * 2500.0, gradient[1] * 0.25)
    if (Math.abs(spread.stdDev - expected) > 1e-12 * spread.stdDev) fail("standard deviation")
    val exact = colburnNusselt(re = measured(5e4), pr = measured(5.0))
    if (exact.stdDev != 0.0) fail("exact inputs")
    val near = colburnNusselt(re = measured(1.05e4, 1000.0), pr = measured(0.8, 0.1))
    if (near.warnings.size != 1 || near.warnings[0].kind != "near_limit") fail("warning")
    expectFail(ErrorKind.INVALID_STD_DEV) { measured(1.0, -1.0) }
    expectFail(ErrorKind.INVALID_CORRELATION) {
        colburnNusseltPropagate(doubleArrayOf(5e4, 5.0), doubleArrayOf(1.0, 1.0),
            arrayOf(doubleArrayOf(1.0, 2.0), doubleArrayOf(2.0, 1.0)))
    }
    val independent = colburnNusseltPropagate(value = doubleArrayOf(5e4, 5.0), stdDev = doubleArrayOf(2500.0, 0.25))
    if (independent.stdDev != spread.stdDev) fail("default correlation")
    println("Kotlin errors, results with a standard deviation and metadata: PASS")
}

private fun page() {
    val page = Files.readString(Path.of("kotlin/README.md"))
    if (page.contains("<!-- package: in preparation -->")) fail("the page says the package is in preparation")
    val lines = page.lines()
    for (name in wrapperNames().filter { !it.endsWith("Propagate") && it != "measured" }) {
        if (lines.none { it.startsWith("| `$name` |") }) fail("no table line for $name")
        if (lines.none { it == "### $name" || it == "### ${name.removeSuffix("F32")}" }) fail("no section for $name")
    }
    for (word in listOf("Maven Central", "Packagist", "NuGet")) {
        if (page.contains(word)) fail("the page names $word")
    }
    println("Kotlin page: PASS")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> fail("test name: coverage, replay, errors or page")
    }
}
