import com.ricemath.chemprops.ChemProps
import com.ricemath.chemprops.ChempropsException
import com.ricemath.chemprops.Measured
import com.ricemath.chemprops.kotlin.antoinePressure
import com.ricemath.chemprops.kotlin.cgTcPropagate
import com.ricemath.chemprops.kotlin.isInchikey
import com.ricemath.chemprops.kotlin.parseRecord
import com.ricemath.chemprops.kotlin.recordEval
import java.io.ByteArrayOutputStream
import java.io.PrintStream
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.lang.reflect.Modifier
import java.nio.file.Files
import java.nio.file.Path
import kotlin.math.abs
import kotlin.math.max

// Tests of the Kotlin package. Run: TestMainKt coverage | replay | errors | page.
// Each test throws an exception when it fails.

private val facade: Class<*> = Class.forName("com.ricemath.chemprops.kotlin.ChemPropsK")
private val root: Path = Path.of(System.getProperty("chemprops.root", "."))
private const val PREFIX = "rm_chemprops_"
private val headerFiles =
    listOf("capi/include/ricemath_chemprops.h", "capi/include/ricemath_chemprops_uncertain.h")

private fun fail(message: String): Nothing = throw AssertionError(message)

private fun camel(snake: String): String {
    val parts = snake.split("_")
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercaseChar) }
}

private fun number(s: String): Double =
    when (s) {
        "-", "nan" -> Double.NaN
        "inf" -> Double.POSITIVE_INFINITY
        "-inf" -> Double.NEGATIVE_INFINITY
        else -> s.toDouble()
    }

private fun list(s: String?): DoubleArray =
    if (s == null || s == "-") DoubleArray(0) else s.split(",").map(::number).toDoubleArray()

private fun table(name: String): List<List<String>> =
    Files.readAllLines(root.resolve("tests/fixtures/$name"))
        .filter { !it.startsWith("#") && it.isNotEmpty() }
        .drop(1)
        .map { it.split("\t") }

private class Param(val pointer: Boolean, val name: String)

private class CFunction(val name: String, val params: List<Param>)

private fun header(file: String): List<CFunction> {
    val text = Files.readString(root.resolve(file))
    val fn = Regex("^(?:const char \\*|int32_t )(rm_chemprops_\\w+)\\((.*?)\\);", RegexOption.MULTILINE)
    val param = Regex("(?:const )?(\\w+)\\s*(\\*?)\\s*(\\w+)")
    return fn.findAll(text).map { m ->
        val params =
            if (m.groupValues[2] == "void") {
                emptyList()
            } else {
                m.groupValues[2].split(",").map { p ->
                    val pm = param.matchEntire(p.trim()) ?: fail("cannot read parameter $p")
                    Param(pm.groupValues[2].isNotEmpty(), pm.groupValues[3])
                }
            }
        CFunction(m.groupValues[1], params)
    }.toList()
}

private fun wrapperMethods(): List<Method> = facade.methods.filter { Modifier.isStatic(it.modifiers) && !it.isSynthetic }

// ---- coverage ----

private fun hasWrapper(name: String, methods: List<Method>): Boolean {
    val single = name.endsWith("_f32")
    val base = name.removePrefix(PREFIX).removeSuffix("_f32")
    val uncertain = base.endsWith("_u")
    val plain = base.removeSuffix("_u")
    if (single && (uncertain || plain.endsWith("_propagate"))) return false
    val floats = setOf<Class<*>>(Float::class.javaPrimitiveType!!, FloatArray::class.java)
    return methods.any { m ->
        m.name == camel(plain) &&
            (!uncertain || m.parameterTypes.any { it == Measured::class.java }) &&
            (!single || m.parameterTypes.any { it in floats })
    }
}

private fun missingFunctions(names: List<String>, reasons: Set<String>, methods: List<Method>): List<String> =
    names.filter { !hasWrapper(it, methods) && it !in reasons }

private fun coverage() {
    val names = headerFiles.flatMap { f -> header(f).map { it.name } }
    if (names.isEmpty()) fail("the C headers have no function")
    val lines = Files.readAllLines(root.resolve("kotlin/not-in-this-package.tsv")).filter { it.isNotBlank() }
    val reasons = HashMap<String, String>()
    for (line in lines) {
        val cols = line.split("\t")
        if (cols.size != 2 || cols[1].isBlank()) fail("bad line in not-in-this-package.tsv: $line")
        reasons[cols[0]] = cols[1]
    }
    val methods = wrapperMethods()
    val missing = missingFunctions(names, reasons.keys, methods).toMutableList()
    for (name in reasons.keys) {
        if (name !in names) missing.add("not-in-this-package.tsv names $name, which is not in the headers")
        if (hasWrapper(name, methods)) missing.add("not-in-this-package.tsv lists $name, which has a call")
    }
    if (missing.isNotEmpty()) fail("coverage: no Kotlin call and no reason for $missing")
    // A function with no call and no line must fail and be named.
    val probe = "${PREFIX}no_such_function_for_the_probe"
    val seen = missingFunctions(names + probe, reasons.keys, methods)
    if (seen != listOf(probe)) fail("the coverage check did not name the probe function: $seen")
    println("header functions ${names.size}, with a reason ${reasons.size}")
    println("coverage OK")
}

// ---- replay ----

private class Outcome(val values: DoubleArray?, val error: ChempropsException?)

private val cases = HashMap<String, HashMap<String, String>>()
private val records = HashMap<String, String>()
private val replayed = HashSet<String>()

private fun loadFixtures() {
    for (f in table("cases.tsv")) cases.getOrPut(f[0]) { HashMap() }[f[1]] = f[2]
    for (line in Files.readAllLines(root.resolve("tests/fixtures/records.tsv"))) {
        if (!line.startsWith("#") && !line.startsWith("record\t")) {
            records[line.substringBefore('\t')] = line.substringAfter('\t')
        }
    }
}

private fun shape(v: DoubleArray, single: Boolean): Any = if (single) FloatArray(v.size) { v[it].toFloat() } else v

private fun invoke(m: Method, args: List<Any>): Any? {
    try {
        return m.invoke(null, *args.toTypedArray())
    } catch (e: InvocationTargetException) {
        throw e.cause ?: e
    }
}

private fun scalarClass(single: Boolean): Class<*> =
    (if (single) Float::class.javaPrimitiveType else Double::class.javaPrimitiveType)!!

private fun arrayClass(single: Boolean): Class<*> = if (single) FloatArray::class.java else DoubleArray::class.java

private fun runRow(header: Map<String, CFunction>, row: List<String>, single: Boolean): Outcome {
    val key = row[0]
    val c = cases[row[1]] ?: fail("no case ${row[1]}")
    val t = number(row[2])
    val x = list(row[3])
    replayed.add(camel(key))
    try {
        if (key == "parse_record" || key == "record_eval") {
            val rec = parseRecord(records[c["record"]] ?: fail("no record")) ?: fail("record is empty")
            if (key == "parse_record") {
                return Outcome(doubleArrayOf(rec.tmin(), rec.tmax()) + rec.coefficients(), null)
            }
            val y = if (single) recordEval(rec, t.toFloat()).toDouble() else recordEval(rec, t)
            return Outcome(doubleArrayOf(y), null)
        }
        val args = ArrayList<Any>()
        val types = ArrayList<Class<*>>()
        if (key == "group_sum") {
            args.add(shape(list(c["counts"]), single))
            args.add(shape(list(c["values"]), single))
            types.add(arrayClass(single))
            types.add(arrayClass(single))
        } else {
            var xi = 0
            for (p in (header[key] ?: fail("no header function $key")).params) {
                if (p.name == "out" || p.name == "detail") continue
                if (p.pointer) {
                    args.add(shape(list(c[p.name]), single))
                    types.add(arrayClass(single))
                    continue
                }
                val v =
                    when {
                        p.name == "t" -> t
                        c.containsKey(p.name) -> list(c[p.name])[0]
                        else -> x[xi++]
                    }
                args.add(if (single) v.toFloat() else v)
                types.add(scalarClass(single))
            }
        }
        val m = facade.getMethod(camel(key), *types.toTypedArray())
        return Outcome(doubleArrayOf((invoke(m, args) as Number).toDouble()), null)
    } catch (e: ChempropsException) {
        return Outcome(null, e)
    }
}

private fun headerMap(single: Boolean): Map<String, CFunction> {
    val map = HashMap<String, CFunction>()
    for (f in header(headerFiles[0])) {
        val base = f.name.removePrefix(PREFIX)
        if (single == base.endsWith("_f32")) map[if (single) base.removeSuffix("_f32") else base] = f
    }
    return map
}

private fun checkError(at: String, expected: String, err: ChempropsException?): String? {
    if (err == null) return "$at: expected error $expected, got a value"
    if (expected.startsWith("InvalidInput:")) {
        val field = expected.removePrefix("InvalidInput:")
        if (err.kind() != ChempropsException.Kind.INVALID_INPUT || err.field() != field) {
            return "$at: expected $expected, got ${err.message}"
        }
    } else if (err.kind() != ChempropsException.Kind.NO_VALUE) {
        return "$at: expected NoValue, got ${err.message}"
    }
    return null
}

private fun replayTable(file: String, single: Boolean, counts: IntArray): List<String> {
    val header = headerMap(single)
    val eps = Math.scalb(1.0, if (single) -23 else -52)
    val failures = ArrayList<String>()
    for (row in table(file)) {
        val o = runRow(header, row, single)
        counts[0]++
        val at = "$file ${row[0]} case ${row[1]} t ${row[2]} x ${row[3]} i ${row[4]}"
        if (row[5] != "-") {
            counts[1]++
            checkError(at, row[5], o.error)?.let { failures.add(it) }
            continue
        }
        val values = o.values
        if (values == null) {
            failures.add("$at: unexpected ${o.error?.message}")
            continue
        }
        val i = if (row[4] == "-") 0 else row[4].toInt()
        val want = number(row[6])
        val bound = number(row[8]) * eps * number(row[7])
        if (!(abs(values[i] - want) <= bound)) failures.add("$at: got ${values[i]} oracle $want bound $bound")
    }
    return failures
}

private fun expansion(): Int {
    var count = 0
    for (single in listOf(false, true)) {
        for (file in listOf("inverse", "mixture")) {
            val inverse = file == "inverse"
            for (line in Files.readAllLines(root.resolve("tests/data/$file.tsv"))) {
                if (line.startsWith("#") || line.isBlank()) continue
                val f = line.split("\t")
                val values = ArrayList<Any>()
                val types = ArrayList<Class<*>>()
                if (inverse || f[0].startsWith("kay_")) {
                    val a = list(f[1].replace(' ', ','))
                    val wide = f[0].startsWith("wagner") || Regex("dippr_10[25]_.*").matches(f[0])
                    val n = if (inverse) (if (wide) 4 else 5) else a.size
                    values.add(shape(a.copyOf(n), single))
                    types.add(arrayClass(single))
                    if (!inverse) {
                        values.add(shape(list(f[2].replace(' ', ',')), single))
                        types.add(arrayClass(single))
                    } else {
                        for (k in n until a.size) {
                            values.add(if (single) a[k].toFloat() else a[k])
                            types.add(scalarClass(single))
                        }
                    }
                }
                val first = if (inverse) 3 else if (f[0].startsWith("kay_")) 4 else 1
                val end = if (inverse) 6 else if (f[3] == "-") 3 else 4
                for (k in first until end) {
                    val v = f[k].toDouble()
                    values.add(if (single) v.toFloat() else v)
                    types.add(scalarClass(single))
                }
                val m = facade.getMethod(camel(f[0]), *types.toTypedArray())
                replayed.add(camel(f[0]))
                val got = (invoke(m, values) as Number).toDouble()
                val want = f[if (inverse) 2 else 4].toDouble()
                val eps = Math.scalb(1.0, if (single) -23 else -52)
                val tolerance = if (inverse) (if (single) 1e-5 else 1e-8) * want else 4 * eps * max(abs(want), 1e-300)
                if (!(abs(got - want) <= tolerance)) fail("$line: $got")
                values[0] =
                    if (types[0].isArray) shape(doubleArrayOf(Double.NaN), single) else if (single) Float.NaN else Double.NaN
                try {
                    invoke(m, values)
                    fail("invalid input accepted: ${f[0]}")
                } catch (e: ChempropsException) {
                    // expected
                } catch (e: IllegalArgumentException) {
                    // expected
                }
                count++
            }
        }
    }
    return count
}

private fun replay() {
    loadFixtures()
    val rows = expansion()
    if (rows == 0) fail("the expansion tables have no row")
    println("expansion references and invalid inputs: $rows passed")
    val c64 = IntArray(2)
    val c32 = IntArray(2)
    val failures = ArrayList<String>()
    failures.addAll(replayTable("values.tsv", false, c64))
    failures.addAll(replayTable("values_f32.tsv", true, c32))
    println("replay f64 rows ${c64[0]} error rows ${c64[1]}")
    println("replay f32 rows ${c32[0]} error rows ${c32[1]}")
    if (c64[0] == 0 || c32[0] == 0 || c64[1] == 0) failures.add("too few rows replayed")
    val unreplayed = wrapperMethods().map { it.name }.toSortedSet().filter { it !in replayed }
    for (name in unreplayed) println("no replay data: $name (the replay tables of the Java tests have no row for it)")
    if (failures.isNotEmpty()) {
        failures.take(20).forEach(System.err::println)
        fail("replay: ${failures.size} rows differ")
    }
    println("replay OK")
}

// ---- errors ----

private fun expectError(what: String, kind: ChempropsException.Kind, field: String, body: () -> Unit) {
    try {
        body()
    } catch (e: ChempropsException) {
        if (e.kind() != kind || e.field() != field) fail("$what: got ${e.kind()} ${e.field()}")
        return
    }
    fail("$what: no exception")
}

private fun errors() {
    expectError("NaN input", ChempropsException.Kind.INVALID_INPUT, "t") {
        antoinePressure(a = 4.0, b = 1200.0, c = -50.0, t = Double.NaN)
    }
    expectError("NaN input, float", ChempropsException.Kind.INVALID_INPUT, "t") {
        antoinePressure(a = 4.0f, b = 1200.0f, c = -50.0f, t = Float.NaN)
    }
    expectError("negative standard deviation", ChempropsException.Kind.INVALID_INPUT, "std_dev") {
        Measured(1.0, -1.0)
    }
    try {
        cgTcPropagate(doubleArrayOf(1.0, 2.0), doubleArrayOf(0.1, 0.1))
        fail("an array of the wrong length was accepted")
    } catch (e: IllegalArgumentException) {
        // expected
    } catch (e: ChempropsException) {
        // expected
    }
    if (parseRecord("") != null || parseRecord("# comment") != null) fail("an empty line gave a record")
    if (isInchikey("not a key")) fail("a wrong text passed as an InChIKey")
    val p =
        antoinePressure(Measured.exact(4.0), Measured.exact(1200.0), Measured.exact(-50.0), Measured(300.0, 0.5))
    if (!(p.stdDev() > 0.0) || p.gradient().size != 4) fail("the Measured call gave $p")
    val plain = antoinePressure(4.0, 1200.0, -50.0, 300.0)
    if (plain.toRawBits() != p.value().toRawBits()) fail("plain and Measured calls differ")
    if (ChemProps.version() != com.ricemath.chemprops.kotlin.version()) fail("version differs")
    println("errors OK")
}

// ---- page ----

private fun block(text: String, from: Int, fence: String): String {
    val start = text.indexOf(fence, from)
    if (start < 0) fail("the page has no block $fence")
    val body = start + fence.length
    return text.substring(body, text.indexOf("\n```", body)).trim()
}

private fun page() {
    val readme = Files.readString(root.resolve("kotlin/README.md"))
    if (readme.contains("<!-- package: in preparation -->")) fail("the page says the package is in preparation")
    val source = Files.readString(root.resolve("kotlin/src/test/kotlin/Example.kt")).trim()
    if (block(readme, 0, "```kotlin\n") != source) fail("the example of the page is not Example.kt")
    val printsAt = readme.indexOf("It prints:")
    if (printsAt < 0) fail("the page has no 'It prints:'")
    val expected = block(readme, printsAt, "```text\n")
    val saved = System.out
    val buffer = ByteArrayOutputStream()
    System.setOut(PrintStream(buffer, true, Charsets.UTF_8))
    try {
        Class.forName("ExampleKt").getMethod("main").invoke(null)
    } finally {
        System.setOut(saved)
    }
    val output = buffer.toString(Charsets.UTF_8).trim()
    if (output != expected) fail("the example printed:\n$output\nthe page says:\n$expected")
    for (name in wrapperMethods().map { it.name }.toSortedSet()) {
        if (!readme.contains("| `$name` |")) fail("the page has no table line for $name")
    }
    println("page OK")
}

fun main(args: Array<String>) {
    if (args.isEmpty()) fail("name a test: coverage, replay, errors or page")
    for (name in args) {
        when (name) {
            "coverage" -> coverage()
            "replay" -> replay()
            "errors" -> errors()
            "page" -> page()
            else -> fail("unknown test $name")
        }
    }
}
