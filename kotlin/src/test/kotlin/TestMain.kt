// Copyright (c) 2026 Kevin J. Rice
import com.ricemath.platesshells.kotlin.AnnularEdge
import com.ricemath.platesshells.kotlin.Edge
import com.ricemath.platesshells.kotlin.ErrorKind
import com.ricemath.platesshells.kotlin.LevyEdge
import com.ricemath.platesshells.kotlin.Measured
import com.ricemath.platesshells.kotlin.MeasuredPlate
import com.ricemath.platesshells.kotlin.Output
import com.ricemath.platesshells.kotlin.Plate
import com.ricemath.platesshells.kotlin.PlateF32
import com.ricemath.platesshells.kotlin.PlatesException
import com.ricemath.platesshells.kotlin.PlatesShells
import com.ricemath.platesshells.kotlin.Result2
import com.ricemath.platesshells.kotlin.Result2F32
import com.ricemath.platesshells.kotlin.Result4
import com.ricemath.platesshells.kotlin.Result4F32
import com.ricemath.platesshells.kotlin.Result5
import com.ricemath.platesshells.kotlin.Result5F32
import com.ricemath.platesshells.kotlin.ResultMoments
import com.ricemath.platesshells.kotlin.ResultMomentsF32
import com.ricemath.platesshells.kotlin.ResultOffcentre
import com.ricemath.platesshells.kotlin.Uncertain2
import com.ricemath.platesshells.kotlin.Uncertain5
import java.nio.file.Files
import java.nio.file.Path
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.ulp

private const val MAIN_DIR = "kotlin/src/main/kotlin/com/ricemath/platesshells/kotlin"

// Names of the C functions that a replay called, with the suffix of the form.
private val replayed = mutableSetOf<String>()

private fun must(ok: Boolean, message: () -> String) {
    if (!ok) throw AssertionError(message())
}

private fun number(value: String): Double = when (value.lowercase()) {
    "nan" -> Double.NaN
    "inf" -> Double.POSITIVE_INFINITY
    "-inf" -> Double.NEGATIVE_INFINITY
    else -> value.toDouble()
}

private fun numbers(text: String): DoubleArray = text.split(",").map { number(it) }.toDoubleArray()

private fun floats(vararg d: Double): FloatArray = FloatArray(d.size) { d[it].toFloat() }

private fun f(vararg x: Float): DoubleArray = DoubleArray(x.size) { x[it].toDouble() }

private fun rows(path: String): List<List<String>> = Files.readAllLines(Path.of(path))
    .filter { !it.startsWith("#") && !it.startsWith("function") }
    .map { it.split("\t") }

private fun comps(r: Any): DoubleArray = when (r) {
    is Result5 -> doubleArrayOf(r.w, r.slope, r.mr, r.mt, r.shear)
    is Result5F32 -> f(r.w, r.slope, r.mr, r.mt, r.shear)
    is Result4 -> doubleArrayOf(r.w, r.slope, r.mx, r.qx)
    is Result4F32 -> f(r.w, r.slope, r.mx, r.qx)
    is Result2 -> doubleArrayOf(r.nMeridian, r.nHoop)
    is Result2F32 -> f(r.nMeridian, r.nHoop)
    is ResultMoments -> doubleArrayOf(r.w, r.mx, r.my, r.mxy)
    is ResultMomentsF32 -> f(r.w, r.mx, r.my, r.mxy)
    is ResultOffcentre -> doubleArrayOf(r.w, r.mr, r.mt, r.mrt)
    else -> throw AssertionError("unknown result " + r)
}

private fun calc64(name: String, edge: Edge, a: DoubleArray): Any {
    val p = if (a.size >= 3) Plate(a[0], a[1], a[2]) else Plate(1.0, 1.0, 0.3)
    val size = doubleArrayOf(a.getOrElse(3) { 0.0 }, a.getOrElse(4) { 0.0 })
    val at = doubleArrayOf(a.getOrElse(6) { 0.0 }, a.getOrElse(7) { 0.0 })
    return when (name) {
        "circular_uniform" -> PlatesShells.circularUniform(p, edge, a[3], a[4], a[5])
        "annular_uniform" -> PlatesShells.annularUniform(p, edge, a[3], a[4], a[5], a[6])
        "annular_inner_load" -> PlatesShells.annularInnerLoad(p, edge, a[3], a[4], a[5], a[6])
        "circular_point" -> PlatesShells.circularPoint(p, edge, a[3], a[4], a[5])
        "circular_patch" -> PlatesShells.circularPatch(p, edge, a[3], a[4], a[5], a[6])
        "cylinder_edge" -> PlatesShells.cylinderEdge(p, a[3], doubleArrayOf(a[4], a[5]), a[6])
        "spherical_dome_weight" -> PlatesShells.sphericalDomeWeight(a[0], a[1], a[2])
        "spherical_dome_snow" -> PlatesShells.sphericalDomeSnow(a[0], a[1], a[2])
        "conical_roof_weight" -> PlatesShells.conicalRoofWeight(a[0], a[1], a[2])
        "levy_simply_supported" -> PlatesShells.levySimplySupported(p, size, a[5], at, a[8].toInt())
        "levy_clamped" -> PlatesShells.levyClamped(p, size, a[5], at, a[8].toInt())
        "circular_offcentre" ->
            PlatesShells.circularOffcentre(p, edge, a[3], a[4], a[5], at, a[8].toInt())
        "sphere_pressure" -> PlatesShells.spherePressure(a[0], a[1])
        "cylinder_pressure" -> PlatesShells.cylinderPressure(a[0], a[1])
        "cone_pressure" -> PlatesShells.conePressure(a[0], a[1], a[2])
        "ellipsoid_pressure" -> PlatesShells.ellipsoidPressure(a[0], a[1], a[2], a[3])
        "torus_pressure" -> PlatesShells.torusPressure(a[0], a[1], a[2], a[3])
        "navier_uniform" -> PlatesShells.navierUniform(p, size, a[5], at, a[8].toInt())
        "navier_patch" -> PlatesShells.navierPatch(
            p, size, a[5], doubleArrayOf(a[6], a[7], a[8], a[9]), doubleArrayOf(a[10], a[11]),
            a[12].toInt(),
        )
        "navier_point" -> PlatesShells.navierPoint(
            p, size, a[5], doubleArrayOf(a[6], a[7]), doubleArrayOf(a[8], a[9]), a[10].toInt(),
        )
        else -> throw AssertionError("Unknown function $name")
    }
}

private fun calc32(name: String, edge: Edge, d: DoubleArray): Any {
    val a = d.map { it.toFloat() }
    val p = if (a.size >= 3) PlateF32(a[0], a[1], a[2]) else PlateF32(1f, 1f, 0.3f)
    val size = floatArrayOf(a.getOrElse(3) { 0f }, a.getOrElse(4) { 0f })
    val at = floatArrayOf(a.getOrElse(6) { 0f }, a.getOrElse(7) { 0f })
    return when (name) {
        "circular_uniform" -> PlatesShells.circularUniform(p, edge, a[3], a[4], a[5])
        "annular_uniform" -> PlatesShells.annularUniform(p, edge, a[3], a[4], a[5], a[6])
        "annular_inner_load" -> PlatesShells.annularInnerLoad(p, edge, a[3], a[4], a[5], a[6])
        "circular_point" -> PlatesShells.circularPoint(p, edge, a[3], a[4], a[5])
        "circular_patch" -> PlatesShells.circularPatch(p, edge, a[3], a[4], a[5], a[6])
        "cylinder_edge" -> PlatesShells.cylinderEdge(p, a[3], floatArrayOf(a[4], a[5]), a[6])
        "spherical_dome_weight" -> PlatesShells.sphericalDomeWeight(a[0], a[1], a[2])
        "spherical_dome_snow" -> PlatesShells.sphericalDomeSnow(a[0], a[1], a[2])
        "conical_roof_weight" -> PlatesShells.conicalRoofWeight(a[0], a[1], a[2])
        "levy_simply_supported" -> PlatesShells.levySimplySupported(p, size, a[5], at, d[8].toInt())
        "levy_clamped" -> PlatesShells.levyClamped(p, size, a[5], at, d[8].toInt())
        "circular_offcentre" ->
            PlatesShells.circularOffcentre(p, edge, a[3], a[4], a[5], at, d[8].toInt())
        "sphere_pressure" -> PlatesShells.spherePressure(a[0], a[1])
        "cylinder_pressure" -> PlatesShells.cylinderPressure(a[0], a[1])
        "cone_pressure" -> PlatesShells.conePressure(a[0], a[1], a[2])
        "ellipsoid_pressure" -> PlatesShells.ellipsoidPressure(a[0], a[1], a[2], a[3])
        "torus_pressure" -> PlatesShells.torusPressure(a[0], a[1], a[2], a[3])
        "navier_uniform" -> PlatesShells.navierUniform(p, size, a[5], at, d[8].toInt())
        "navier_patch" -> PlatesShells.navierPatch(
            p, size, a[5], floatArrayOf(a[6], a[7], a[8], a[9]), floatArrayOf(a[10], a[11]),
            d[12].toInt(),
        )
        "navier_point" -> PlatesShells.navierPoint(
            p, size, a[5], floatArrayOf(a[6], a[7]), floatArrayOf(a[8], a[9]), d[10].toInt(),
        )
        else -> throw AssertionError("Unknown function $name")
    }
}

private fun edgeOf(text: String): Edge = if (text == "clamped") Edge.CLAMPED else Edge.SIMPLY_SUPPORTED

private fun mark(name: String, f32: Boolean) {
    replayed.add(name + if (f32) "_f32" else "")
}

private fun replayCases(f32: Boolean) {
    var count = 0
    var errors = 0
    val names = mutableSetOf<String>()
    for (c in rows("tests/fixtures/" + if (f32) "cases_f32.tsv" else "cases.tsv")) {
        if (c[0] == "plate") continue
        val inputs = c[3].split(",").map { number(it) }.toDoubleArray()
        val id = "${c[0]}:${c[1]}:${c[2]}:${c[4]}:$f32"
        try {
            val edge = edgeOf(c[1])
            val result = if (f32) calc32(c[0], edge, inputs) else calc64(c[0], edge, inputs)
            must(c[5] == "-") { "$id expected rejection" }
            val got = comps(result)[c[4].toInt()]
            val expected = number(c[6])
            val eps = if (f32) 1.0f.ulp.toDouble() else 1.0.ulp
            val bound = number(c[8]) * eps * number(c[7])
            must(got.isFinite() && abs(got - expected) <= bound) {
                "$id got=$got expected=$expected bound=$bound"
            }
            if (c[9] != "-") {
                val x = number(c[9])
                must(abs(got - x) <= bound + abs(x - expected)) { "$id route X" }
            }
        } catch (error: PlatesException) {
            must(c[5] != "-") { "$id unexpected $error" }
            must(error.kind() == ErrorKind.INVALID_INPUT) { "$id error kind" }
            must(error.detail().field() == c[5].split(":")[1]) { "$id error field: $error" }
            errors++
        }
        count++
        names.add(c[0])
    }
    names.forEach { mark(it, f32) }
    must(names.size == 19 && count > 5000 && errors > 0) { "replay coverage $count" }
    println("replay ${if (f32) "float" else "double"}: $count rows, $errors errors")
}

private fun annularEdge(s: String): AnnularEdge = when (s) {
    "ss" -> AnnularEdge.SIMPLY_SUPPORTED
    "clamped" -> AnnularEdge.CLAMPED
    "guided" -> AnnularEdge.GUIDED
    else -> AnnularEdge.FREE
}

private fun levyEdge(s: String): LevyEdge = when (s) {
    "ss" -> LevyEdge.SIMPLY_SUPPORTED
    "clamped" -> LevyEdge.CLAMPED
    else -> LevyEdge.FREE
}

private fun replayAnnular(f32: Boolean) {
    var count = 0
    val file = "tests/data/annular_edges" + (if (f32) "_f32" else "") + ".tsv"
    for (c in rows(file)) {
        val a = numbers(c[3])
        val e = c[1].split(",").map { annularEdge(it) }.toTypedArray()
        val ring = c[0] == "annular_ring"
        val r: Any = if (f32) {
            val x = a.map { it.toFloat() }
            val p = PlateF32(x[0], x[1], x[2])
            if (ring) PlatesShells.annularRing(p, e, x[3], x[4], x[5], x[6], x[7])
            else PlatesShells.annularUniformEdges(p, e, x[3], x[4], x[5], x[7])
        } else {
            val p = Plate(a[0], a[1], a[2])
            if (ring) PlatesShells.annularRing(p, e, a[3], a[4], a[5], a[6], a[7])
            else PlatesShells.annularUniformEdges(p, e, a[3], a[4], a[5], a[7])
        }
        mark(if (ring) "annular_ring" else "annular_uniform_edges", f32)
        val eps = if (f32) 1.0f.ulp.toDouble() else 1.0.ulp
        val bound = c[8].toDouble() * eps * c[7].toDouble()
        val got = comps(r)[c[4].toInt()]
        must(got.isFinite() && abs(got - c[6].toDouble()) <= bound) { "$file got=$got $c" }
        count++
    }
    must(count > 1000) { "reference coverage $file" }
    println("annular $file: $count rows")
}

private fun replayLevy() {
    var count = 0
    for (c in rows("tests/data/levy_edges.tsv")) {
        val a = numbers(c[3])
        val p = Plate(a[0], a[1], a[2])
        val e = arrayOf(levyEdge(c[1]), levyEdge(c[2]))
        val size = doubleArrayOf(a[3], a[4])
        val at = doubleArrayOf(c[4].toDouble(), c[5].toDouble())
        val terms = c[6].toInt()
        val r = when (c[0]) {
            "uniform" -> PlatesShells.levyEdgesUniform(p, e, size, a[5], at, terms)
            "hydrostatic" ->
                PlatesShells.levyEdgesHydrostatic(p, e, size, doubleArrayOf(a[5], a[6]), at, terms)
            else -> PlatesShells.levyEdgesPoint(p, e, size, a[5], doubleArrayOf(a[6], a[7]), at, terms)
        }
        mark("levy_edges_" + (if (c[0] == "point") "point" else c[0]), false)
        val got = comps(r)[c[7].toInt()]
        must(got.isFinite() && abs(got - c[8].toDouble()) <= 1e-10 * c[9].toDouble()) { "levy $c" }
        count++
    }
    must(count > 1000) { "levy coverage" }
    println("levy_edges: $count rows")
}

private fun replayOffcentre() {
    var count = 0
    for (c in rows("tests/data/circular_offcentre.tsv").filter { it[0] == "circular_offcentre" }) {
        val a = numbers(c[3])
        val r = PlatesShells.circularOffcentre(
            Plate(a[0], a[1], a[2]), edgeOf(c[1]), a[3], a[4], a[5], doubleArrayOf(a[6], a[7]),
            a[8].toInt(),
        )
        val got = comps(r)[c[4].toInt()]
        must(abs(got - number(c[6])) <= number(c[8]) * 1.0.ulp * number(c[7])) { "offcentre $c" }
        count++
    }
    must(count == 432) { "offcentre rows $count" }
    mark("circular_offcentre", false)
    println("circular_offcentre: $count rows")
}

private fun close(got: Double, want: Double): Boolean =
    abs(got - want) <= 1e-9 * max(abs(want), 1e-12) + 1e-300

private fun outputs(r: Any): List<Output> = when (r) {
    is Uncertain5 -> listOf(r.w, r.slope, r.mr, r.mt, r.shear)
    is Uncertain2 -> listOf(r.nMeridian, r.nHoop)
    else -> throw AssertionError("not uncertain $r")
}

private fun uncertain(fn: String, edge: Edge, m: List<Measured>): Any {
    val p = if (m.size >= 3) MeasuredPlate(m[0], m[1], m[2]) else MeasuredPlate(m[0], m[0], m[0])
    return when (fn) {
        "circular_uniform" -> PlatesShells.circularUniform(p, edge, m[3], m[4], m[5])
        "circular_point" -> PlatesShells.circularPoint(p, edge, m[3], m[4], m[5])
        "circular_patch" -> PlatesShells.circularPatch(p, edge, m[3], m[4], m[5], m[6])
        "annular_uniform" -> PlatesShells.annularUniform(p, edge, m[3], m[4], m[5], m[6])
        "annular_inner_load" -> PlatesShells.annularInnerLoad(p, edge, m[3], m[4], m[5], m[6])
        "sphere_pressure" -> PlatesShells.spherePressure(m[0], m[1])
        "cylinder_pressure" -> PlatesShells.cylinderPressure(m[0], m[1])
        "cone_pressure" -> PlatesShells.conePressure(m[0], m[1], m[2])
        "ellipsoid_pressure" -> PlatesShells.ellipsoidPressure(m[0], m[1], m[2], m[3])
        "torus_pressure" -> PlatesShells.torusPressure(m[0], m[1], m[2], m[3])
        "spherical_dome_weight" -> PlatesShells.sphericalDomeWeight(m[0], m[1], m[2])
        "spherical_dome_snow" -> PlatesShells.sphericalDomeSnow(m[0], m[1], m[2])
        "conical_roof_weight" -> PlatesShells.conicalRoofWeight(m[0], m[1], m[2])
        else -> throw AssertionError(fn)
    }
}

private fun replayUncertain() {
    var count = 0
    for (c in rows("tests/data/uncertain_reference.tsv")) {
        if (c[0] == "plate") continue
        val edge = edgeOf(c[1])
        val v = numbers(c[2])
        val s = numbers(c[3])
        val index = c[4].toInt()
        val out = outputs(uncertain(c[0], edge, v.indices.map { Measured(v[it], s[it]) }))[index]
        val plain = comps(calc64(c[0], edge, v))[index]
        must(out.value.toBits() == plain.toBits()) { "${c[0]} value bits" }
        must(close(out.value, c[5].toDouble())) { "${c[0]} value" }
        must(close(out.stdDev, c[7].toDouble())) { "${c[0]} std_dev" }
        val g = numbers(c[6])
        val got = out.gradient
        must(g.size == got.size) { "${c[0]} gradient length" }
        for (i in g.indices) {
            must(close(got[i], g[i]) || abs(got[i] - g[i]) < 1e-12) { "${c[0]} gradient $i" }
        }
        mark(c[0] + "_u", false)
        count++
    }
    must(count > 50) { "uncertain rows $count" }
    println("uncertain_reference: $count rows")
}

private fun camel(name: String): String =
    name.split("_").let { it[0] + it.drop(1).joinToString("") { w -> w.replaceFirstChar(Char::uppercase) } }

private fun headerNames(): List<String> {
    val found = mutableSetOf<String>()
    for (h in listOf("ricemath_platesshells.h", "ricemath_platesshells_uncertain.h")) {
        val text = Files.readString(Path.of("capi/include/$h"))
        Regex("rm_platesshells_(\\w+)\\(").findAll(text).forEach { found.add(it.groupValues[1]) }
    }
    return found.sorted()
}

private fun report(names: List<String>) {
    val listed = Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv")).map { it.split("\t")[0] }
    for (n in names) {
        if (!replayed.contains(n) && !listed.contains("rm_platesshells_$n")) {
            println("no replay data: rm_platesshells_$n (the data files have no rows for this call)")
        }
    }
}

private fun replay() {
    replayCases(false)
    replayCases(true)
    replayAnnular(false)
    replayAnnular(true)
    replayLevy()
    replayOffcentre()
    replayUncertain()
    report(headerNames())
    println("REPLAY GREEN")
}

private fun coverage() {
    val names = headerNames()
    must(names.isNotEmpty()) { "no C function name found in the headers" }
    val wrapper = Files.readString(Path.of("$MAIN_DIR/PlatesShells.kt"))
    val skipped = Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv"))
        .filter { it.isNotBlank() }
        .map { it.split("\t") }
    skipped.forEach { must(it.size == 2 && it[1].isNotBlank()) { "tsv line needs a reason: $it" } }
    val listed = skipped.map { it[0] }.toSet()
    for (n in names) {
        val full = "rm_platesshells_$n"
        must(wrapper.contains("`$full`") || listed.contains(full)) {
            "C function without a Kotlin call or a reason: $full"
        }
    }
    println("coverage: ${names.size} C functions, ${listed.size} listed with a reason")
}

private fun expectKind(kind: ErrorKind, field: String?, call: () -> Unit) {
    try {
        call()
    } catch (error: PlatesException) {
        must(error.kind() == kind) { "kind ${error.kind()} want $kind" }
        must(field == null || error.detail().field() == field) { "field ${error.detail().field()}" }
        return
    }
    throw AssertionError("call accepted bad input")
}

private fun errors() {
    must(PlatesShells.version().isNotEmpty()) { "version" }
    must(PlatesShells.errorKind(257) == ErrorKind.INVALID_INPUT) { "error kind 257" }
    must(PlatesShells.errorKindName(257) == "invalid_input") { "error kind name" }
    must(PlatesShells.errorKind(255) == ErrorKind.UNKNOWN_ERROR) { "unknown kind" }
    must(abs(PlatesShells.seriesSumSt({ k -> Math.scalb(1.0, -k.toInt()) }, 200, 1e-12).sum - 2) < 1e-11) { "ST" }
    val aitken = PlatesShells.seriesSumAitken({ k -> Math.scalb(1.0, -k.toInt()) }, 200, 1e-12)
    must(abs(aitken.sum - 2) < 1e-12 && aitken.terms >= 3) { "Aitken" }
    val sentinel = IllegalArgumentException("callback failed")
    try {
        PlatesShells.seriesSumSt({ _ -> throw sentinel }, 20, 1e-8)
        throw AssertionError("callback exception lost")
    } catch (error: IllegalArgumentException) {
        must(error === sentinel) { "callback identity" }
    }
    expectKind(ErrorKind.INVALID_INPUT, null) { PlatesShells.seriesSumSt({ _ -> 1.0 }, 2, 1e-12) }
    expectKind(ErrorKind.INVALID_INPUT, "radius") { PlatesShells.spherePressure(1.0, -1.0) }
    val p = Plate(12.0, 1.0, 0.3)
    val ae = arrayOf(AnnularEdge.CLAMPED, AnnularEdge.FREE)
    val le = arrayOf(LevyEdge.CLAMPED, LevyEdge.FREE)
    val two = doubleArrayOf(2.0, 3.0)
    val one0 = doubleArrayOf(1.0, 0.0)
    expectKind(ErrorKind.INVALID_INPUT, null) { PlatesShells.annularUniformEdges(p, ae, -1.0, .2, 1.0, .5) }
    expectKind(ErrorKind.INVALID_INPUT, null) { PlatesShells.annularRing(p, ae, 1.0, .2, 1.0, 2.0, .5) }
    expectKind(ErrorKind.INVALID_INPUT, null) { PlatesShells.levyEdgesUniform(p, le, two, 1.0, one0, 0) }
    expectKind(ErrorKind.INVALID_INPUT, null) {
        PlatesShells.levyEdgesHydrostatic(p, le, two, doubleArrayOf(1.0, Double.NaN), one0, 1)
    }
    try {
        PlatesShells.annularUniformEdges(p, arrayOf(AnnularEdge.CLAMPED), 1.0, .2, 1.0, .5)
        throw AssertionError("edge length")
    } catch (expected: IllegalArgumentException) {
        // The wrapper keeps the length check of the Java package.
    }
    for (length in intArrayOf(0, 1, 3)) {
        try {
            PlatesShells.navierUniform(Plate(210e9, .01, .3), DoubleArray(length), 1.0, doubleArrayOf(0.0, 0.0), 1)
            throw AssertionError("array length")
        } catch (expected: IllegalArgumentException) {
            // Exact lengths protect the native reads.
        }
    }
    val d = PlatesShells.levyEdgesUniform(p, le, two, 1.0, one0, 41).w
    val fl = PlatesShells.levyEdgesUniform(PlateF32(12f, 1f, .3f), le, floatArrayOf(2f, 3f), 1f, floatArrayOf(1f, 0f), 41).w
    must(abs(d - fl) <= 1e-4 * abs(d)) { "float Levy" }
    must(PlatesShells.spherePressure(2.0, 3.0).nMeridian == 3.0) { "process continues" }
    uncertainErrors()
    println("ERRORS GREEN")
}

private fun uncertainErrors() {
    for (bad in doubleArrayOf(-1.0, Double.POSITIVE_INFINITY, Double.NaN)) {
        expectKind(ErrorKind.BAD_STD_DEV, "std_dev") { PlatesShells.spherePressure(Measured(1.0, bad), Measured.exact(2.0)) }
    }
    val plate = MeasuredPlate(Measured.exact(12.0), Measured.exact(1.0), Measured.exact(0.3))
    val ex: (Double) -> Measured = { Measured.exact(it) }
    expectKind(ErrorKind.INVALID_INPUT, null) {
        PlatesShells.circularUniform(plate, Edge.CLAMPED, ex(2.0), ex(3.0), ex(3.0))
    }
    val near = PlatesShells.circularUniform(plate, Edge.CLAMPED, ex(2.0), ex(3.0), Measured(1.99, 0.01))
    must(near.warnings.isNotEmpty() && near.warnings[0].contains("r")) { "near limit warning" }
    must(near.w.isAvailable && near.w.stdDev > 0.0) { "near limit still gives the result" }
    val exact = PlatesShells.circularUniform(plate, Edge.CLAMPED, ex(2.0), ex(3.0), ex(0.7))
    must(exact.w.stdDev == 0.0 && exact.warnings.isEmpty()) { "exact inputs give std_dev 0" }
    expectKind(ErrorKind.BAD_CORRELATION, null) {
        PlatesShells.circularUniformPropagate(
            Edge.CLAMPED, doubleArrayOf(12.0, 1.0, 0.3, 2.0, 3.0, 0.7), DoubleArray(6), arrayOf(doubleArrayOf(1.0)),
        )
    }
}

private fun page() {
    val page = Files.readString(Path.of("kotlin/README.md"))
    must(!page.contains("<!-- package: in preparation -->")) { "page still says in preparation" }
    must(page.contains("<!-- functions:begin") && page.contains("<!-- functions:end -->")) { "markers" }
    must(page.contains("## Release notes")) { "release notes" }
    val wrapper = Files.readString(Path.of("$MAIN_DIR/PlatesShells.kt"))
    val functions = Regex("    fun (\\w+)\\(").findAll(wrapper).map { it.groupValues[1] }.toSet()
    must(functions.isNotEmpty()) { "no wrapper function" }
    for (name in functions) must(page.contains("`$name`")) { "page lacks function $name" }
    must(Regex("```kotlin\\n").containsMatchIn(page) && page.contains("Output:\n\n```text\n")) { "example" }
    println("PAGE GREEN")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
    }
}
