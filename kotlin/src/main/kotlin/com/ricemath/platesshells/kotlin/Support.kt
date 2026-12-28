// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.platesshells.kotlin

import com.ricemath.platesshells.Measured as JavaMeasured
import com.ricemath.platesshells.MeasuredPlate as JavaMeasuredPlate
import com.ricemath.platesshells.Output as JavaOutput
import com.ricemath.platesshells.PlatesException as JavaPlatesException
import com.ricemath.platesshells.PlatesShells as JavaPlatesShells
import com.ricemath.platesshells.Uncertain2 as JavaUncertain2
import com.ricemath.platesshells.Uncertain5 as JavaUncertain5

/** The error of a failed call; its `kind` and `detail` say what was wrong. */
typealias PlatesException = JavaPlatesException

/** The kind of an error. */
typealias ErrorKind = JavaPlatesException.Kind

/** How the outer edge of a circular or annular plate is held. */
typealias Edge = JavaPlatesShells.Edge

/** How an edge of an annular plate is held. */
typealias AnnularEdge = JavaPlatesShells.AnnularEdge

/** How an edge of a Levy plate is held. */
typealias LevyEdge = JavaPlatesShells.LevyEdge

/**
 * One measured number: a value and its standard deviation, in the unit of the value.
 * @property value nominal value
 * @property stdDev standard deviation; zero is an exact input
 */
data class Measured(val value: Double, val stdDev: Double = 0.0) {
    companion object {
        /** Makes an exact input with standard deviation zero. */
        fun exact(value: Double): Measured = Measured(value, 0.0)
    }
}

internal fun Measured.toJava(): JavaMeasured = JavaMeasured(value, stdDev)

/**
 * Measured material inputs: modulus, thickness and Poisson ratio.
 * @property e modulus
 * @property h thickness
 * @property nu Poisson ratio
 */
data class MeasuredPlate(val e: Measured, val h: Measured, val nu: Measured)

internal fun MeasuredPlate.toJava(): JavaMeasuredPlate =
    JavaMeasuredPlate(e.toJava(), h.toJava(), nu.toJava())

/** One output of an uncertain call: value, standard deviation and gradient. */
class Output internal constructor(private val java: JavaOutput) {
    /** The name of the output. */
    val name: String get() = java.name()

    /** True when value and standard deviation can be read. */
    val isAvailable: Boolean get() = java.isAvailable()

    /** The value, the same number as the plain result; throws when not available. */
    val value: Double get() = java.value()

    /** The standard deviation, in the unit of the value; throws when not available. */
    val stdDev: Double get() = java.stdDev()

    /** The partial derivatives over all inputs; throws when not available. */
    val gradient: DoubleArray get() = java.gradient()

    override fun toString(): String = java.toString()
}

/**
 * Uncertain plate result with five outputs.
 * @property warnings near-limit warnings; each names an input
 */
data class Uncertain5(
    val w: Output,
    val slope: Output,
    val mr: Output,
    val mt: Output,
    val shear: Output,
    val warnings: List<String>,
)

/**
 * Uncertain shell result with two outputs.
 * @property warnings near-limit warnings; each names an input
 */
data class Uncertain2(val nMeridian: Output, val nHoop: Output, val warnings: List<String>)

internal fun JavaUncertain5.toKotlin(): Uncertain5 = Uncertain5(
    Output(w()), Output(slope()), Output(mr()), Output(mt()), Output(shear()), warnings(),
)

internal fun JavaUncertain2.toKotlin(): Uncertain2 =
    Uncertain2(Output(nMeridian()), Output(nHoop()), warnings())
