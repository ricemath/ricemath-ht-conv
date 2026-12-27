// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
package com.ricemath.htconv.kotlin

typealias Measured = com.ricemath.htconv.Measured
typealias HtConvException = com.ricemath.htconv.HtConvException
typealias ErrorKind = com.ricemath.htconv.HtConvException.Kind

/**
 * A result in double precision.
 * @property value the computed value
 * @property outOfRange zero when in range, otherwise the code of the input that is out of range
 */
data class Estimate(val value: Double, val outOfRange: Int)

/**
 * A result in single precision.
 * @property value the computed value
 * @property outOfRange zero when in range, otherwise the code of the input that is out of range
 */
data class EstimateF32(val value: Float, val outOfRange: Int)

/**
 * A warning of a result with an uncertainty.
 * @property kind the warning kind, for example near_limit
 * @property input the name of the input that causes it
 */
data class WarningNote(val kind: String, val input: String)

/**
 * A result with a standard deviation.
 * @property value the value
 * @property stdDev the standard deviation of the value
 * @property gradient the slope of the value for each input
 * @property warnings the notes of the call, empty when there is none
 */
data class UncertainResult(
    val value: Double,
    val stdDev: Double,
    val gradient: DoubleArray?,
    val warnings: List<WarningNote>,
) {
    override fun equals(other: Any?): Boolean =
        other is UncertainResult && value == other.value && stdDev == other.stdDev &&
            gradient.contentEquals(other.gradient) && warnings == other.warnings

    override fun hashCode(): Int = 31 * value.hashCode() + stdDev.hashCode()
}

/**
 * Makes a measured input.
 * @param value the nominal value
 * @param stdDev the standard deviation, zero for an exact input
 * @return the measured input
 */
fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)

internal fun com.ricemath.htconv.Uncertain.toResult(): UncertainResult =
    UncertainResult(
        value(), stdDev(), gradient(),
        warnings().map { WarningNote(it.kind(), it.input()) },
    )
