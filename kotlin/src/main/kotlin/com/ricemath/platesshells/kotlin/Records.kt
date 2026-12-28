// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Copyright (c) 2026 Kevin J. Rice

package com.ricemath.platesshells.kotlin

import com.ricemath.platesshells.PlatesShells as JavaPlatesShells

/**
 * Material inputs: modulus, thickness and Poisson ratio.
 * @property e e component
 * @property h h component
 * @property nu nu component
 */
data class Plate(val e: Double, val h: Double, val nu: Double)

internal fun Plate.toJava(): JavaPlatesShells.Plate = JavaPlatesShells.Plate(e, h, nu)

/**
 * Material inputs: modulus, thickness and Poisson ratio.
 * @property e e component
 * @property h h component
 * @property nu nu component
 */
data class PlateF32(val e: Float, val h: Float, val nu: Float)

internal fun PlateF32.toJava(): JavaPlatesShells.PlateF32 = JavaPlatesShells.PlateF32(e, h, nu)

/**
 * Calculated components in the input unit system.
 * @property w w component
 * @property slope slope component
 * @property mr mr component
 * @property mt mt component
 * @property shear shear component
 */
data class Result5(val w: Double, val slope: Double, val mr: Double, val mt: Double, val shear: Double)

internal fun JavaPlatesShells.Result5.toKotlin(): Result5 = Result5(w(), slope(), mr(), mt(), shear())

/**
 * Calculated components in the input unit system.
 * @property w w component
 * @property slope slope component
 * @property mx mx component
 * @property qx qx component
 */
data class Result4(val w: Double, val slope: Double, val mx: Double, val qx: Double)

internal fun JavaPlatesShells.Result4.toKotlin(): Result4 = Result4(w(), slope(), mx(), qx())

/**
 * Calculated components in the input unit system.
 * @property nMeridian nMeridian component
 * @property nHoop nHoop component
 */
data class Result2(val nMeridian: Double, val nHoop: Double)

internal fun JavaPlatesShells.Result2.toKotlin(): Result2 = Result2(nMeridian(), nHoop())

/**
 * Calculated components in the input unit system.
 * @property w w component
 * @property mx mx component
 * @property my my component
 * @property mxy mxy component
 */
data class ResultMoments(val w: Double, val mx: Double, val my: Double, val mxy: Double)

internal fun JavaPlatesShells.ResultMoments.toKotlin(): ResultMoments = ResultMoments(w(), mx(), my(), mxy())

/**
 * Calculated components of a circular plate under an off-centre force.
 * @property w deflection
 * @property mr radial bending moment
 * @property mt tangential bending moment
 * @property mrt twisting moment
 */
data class ResultOffcentre(val w: Double, val mr: Double, val mt: Double, val mrt: Double)

internal fun JavaPlatesShells.ResultOffcentre.toKotlin(): ResultOffcentre = ResultOffcentre(w(), mr(), mt(), mrt())

/**
 * Calculated components of a circular plate under an off-centre force, single precision.
 * @property w deflection
 * @property mr radial bending moment
 * @property mt tangential bending moment
 * @property mrt twisting moment
 */
data class ResultOffcentreF32(val w: Float, val mr: Float, val mt: Float, val mrt: Float)

internal fun JavaPlatesShells.ResultOffcentreF32.toKotlin(): ResultOffcentreF32 = ResultOffcentreF32(w(), mr(), mt(), mrt())

/**
 * Calculated components in the input unit system.
 * @property w w component
 * @property slope slope component
 * @property mr mr component
 * @property mt mt component
 * @property shear shear component
 */
data class Result5F32(val w: Float, val slope: Float, val mr: Float, val mt: Float, val shear: Float)

internal fun JavaPlatesShells.Result5F32.toKotlin(): Result5F32 = Result5F32(w(), slope(), mr(), mt(), shear())

/**
 * Calculated components in the input unit system.
 * @property w w component
 * @property slope slope component
 * @property mx mx component
 * @property qx qx component
 */
data class Result4F32(val w: Float, val slope: Float, val mx: Float, val qx: Float)

internal fun JavaPlatesShells.Result4F32.toKotlin(): Result4F32 = Result4F32(w(), slope(), mx(), qx())

/**
 * Calculated components in the input unit system.
 * @property nMeridian nMeridian component
 * @property nHoop nHoop component
 */
data class Result2F32(val nMeridian: Float, val nHoop: Float)

internal fun JavaPlatesShells.Result2F32.toKotlin(): Result2F32 = Result2F32(nMeridian(), nHoop())

/**
 * Calculated components in the input unit system.
 * @property w w component
 * @property mx mx component
 * @property my my component
 * @property mxy mxy component
 */
data class ResultMomentsF32(val w: Float, val mx: Float, val my: Float, val mxy: Float)

internal fun JavaPlatesShells.ResultMomentsF32.toKotlin(): ResultMomentsF32 = ResultMomentsF32(w(), mx(), my(), mxy())

/**
 * Series sum and number of evaluated terms.
 * @property sum estimated sum
 * @property terms unsigned number of terms used
 */
data class SeriesResult(val sum: Double, val terms: Long)

internal fun JavaPlatesShells.SeriesResult.toKotlin(): SeriesResult = SeriesResult(sum(), terms())
