// DO NOT EDIT: written by tools/gen_kotlin.py from the Java package.
// Run `python3 -I tools/gen_kotlin.py` to write it again.
@file:JvmName("ChemPropsK")

package com.ricemath.chemprops.kotlin

import com.ricemath.chemprops.ChemProps
import com.ricemath.chemprops.ChempropsException
import com.ricemath.chemprops.ChempropsRecord
import com.ricemath.chemprops.Measured
import com.ricemath.chemprops.Propagated

/**
 * Returns the version of the C library.
 *
 * @return the crate version text
 */
fun version(): String = ChemProps.version()

/**
 * Checks the syntax of an InChIKey.
 *
 * @param key the text to check
 * @return true when the text has the form of an InChIKey
 */
fun isInchikey(key: String): Boolean = ChemProps.isInchikey(key)

/**
 * Reads one line of text with the coefficients of one chemical and one property.
 *
 * @param line the text line
 * @return the record, or empty for an empty line or a line that starts with `#`
 */
fun parseRecord(line: String): ChempropsRecord? = ChemProps.parseRecord(line).orElse(null)

/**
 * Works out the property of a record at a temperature (f64 form).
 *
 * @param record a record from [parseRecord]
 * @param t the temperature in K
 * @return the property, in the unit of the coefficients of the record
 * @throws ChempropsException when the C library rejects an input
 */
fun recordEval(record: ChempropsRecord, t: Double): Double = ChemProps.recordEval(record, t)

/**
 * Works out the property of a record at a temperature (f32 form).
 *
 * @param record a record from [parseRecord]
 * @param t the temperature in K
 * @return the property, in the unit of the coefficients of the record
 * @throws ChempropsException when the C library rejects an input
 */
fun recordEval(record: ChempropsRecord, t: Float): Float = ChemProps.recordEval(record, t)

/**
 * Calls the C function for Core `cg_tc`; result in K.
 *
 * @param sum the input `sum`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun cgTc(sum: Double): Double = ChemProps.cgTc(sum)

/**
 * Calls the C function for Core `cg_tc`; result in K.
 *
 * @param sum the input `sum`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun cgTc(sum: Float): Float = ChemProps.cgTc(sum)

/**
 * Calls the C function for Core `cg_pc`; result in Pa.
 *
 * @param sum the input `sum`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun cgPc(sum: Double): Double = ChemProps.cgPc(sum)

/**
 * Calls the C function for Core `cg_pc`; result in Pa.
 *
 * @param sum the input `sum`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun cgPc(sum: Float): Float = ChemProps.cgPc(sum)

/**
 * Calls the C function for Core `cg_vc`; result in m^3/mol.
 *
 * @param sum the input `sum`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun cgVc(sum: Double): Double = ChemProps.cgVc(sum)

/**
 * Calls the C function for Core `cg_vc`; result in m^3/mol.
 *
 * @param sum the input `sum`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun cgVc(sum: Float): Float = ChemProps.cgVc(sum)

/**
 * Calls the C function for Core `cg_tb`; result in K.
 *
 * @param sum the input `sum`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun cgTb(sum: Double): Double = ChemProps.cgTb(sum)

/**
 * Calls the C function for Core `cg_tb`; result in K.
 *
 * @param sum the input `sum`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun cgTb(sum: Float): Float = ChemProps.cgTb(sum)

/**
 * Calls the C function for Core `cg_tm`; result in K.
 *
 * @param sum the input `sum`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun cgTm(sum: Double): Double = ChemProps.cgTm(sum)

/**
 * Calls the C function for Core `cg_tm`; result in K.
 *
 * @param sum the input `sum`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun cgTm(sum: Float): Float = ChemProps.cgTm(sum)

/**
 * Calls the C function for Core `cg_omega`; result in dimensionless.
 *
 * @param sum the input `sum`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun cgOmega(sum: Double): Double = ChemProps.cgOmega(sum)

/**
 * Calls the C function for Core `cg_omega`; result in dimensionless.
 *
 * @param sum the input `sum`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun cgOmega(sum: Float): Float = ChemProps.cgOmega(sum)

/**
 * Calls the C function for Core `rackett_volume`; result in m^3/mol.
 *
 * @param tc the input `tc`
 * @param pc the input `pc`
 * @param zra the input `zra`
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun rackettVolume(tc: Double, pc: Double, zra: Double, t: Double): Double =
    ChemProps.rackettVolume(tc, pc, zra, t)

/**
 * Calls the C function for Core `rackett_volume`; result in m^3/mol.
 *
 * @param tc the input `tc`
 * @param pc the input `pc`
 * @param zra the input `zra`
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun rackettVolume(tc: Float, pc: Float, zra: Float, t: Float): Float =
    ChemProps.rackettVolume(tc, pc, zra, t)

/**
 * Calls the C function for Core `rackett_volume_ref`; result in m^3/mol.
 *
 * @param tc the input `tc`
 * @param zra the input `zra`
 * @param tRef the input `t_ref`
 * @param vRef the input `v_ref`
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun rackettVolumeRef(tc: Double, zra: Double, tRef: Double, vRef: Double, t: Double): Double =
    ChemProps.rackettVolumeRef(tc, zra, tRef, vRef, t)

/**
 * Calls the C function for Core `rackett_volume_ref`; result in m^3/mol.
 *
 * @param tc the input `tc`
 * @param zra the input `zra`
 * @param tRef the input `t_ref`
 * @param vRef the input `v_ref`
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun rackettVolumeRef(tc: Float, zra: Float, tRef: Float, vRef: Float, t: Float): Float =
    ChemProps.rackettVolumeRef(tc, zra, tRef, vRef, t)

/**
 * Calls the C function for Core `costald_volume`; result in m^3/mol.
 *
 * @param tc the input `tc`
 * @param vStar the input `v_star`
 * @param omega the input `omega`
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun costaldVolume(tc: Double, vStar: Double, omega: Double, t: Double): Double =
    ChemProps.costaldVolume(tc, vStar, omega, t)

/**
 * Calls the C function for Core `costald_volume`; result in m^3/mol.
 *
 * @param tc the input `tc`
 * @param vStar the input `v_star`
 * @param omega the input `omega`
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun costaldVolume(tc: Float, vStar: Float, omega: Float, t: Float): Float =
    ChemProps.costaldVolume(tc, vStar, omega, t)

/**
 * Calls the C function for Core `dippr_100`; result in caller coefficient units.
 *
 * @param c the input `c` (an array)
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun dippr100(c: DoubleArray, t: Double): Double = ChemProps.dippr100(c, t)

/**
 * Calls the C function for Core `dippr_100`; result in caller coefficient units.
 *
 * @param c the input `c` (an array)
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun dippr100(c: FloatArray, t: Float): Float = ChemProps.dippr100(c, t)

/**
 * Calls the C function for Core `dippr_101`; result in caller coefficient units.
 *
 * @param c the input `c` (an array)
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun dippr101(c: DoubleArray, t: Double): Double = ChemProps.dippr101(c, t)

/**
 * Calls the C function for Core `dippr_101`; result in caller coefficient units.
 *
 * @param c the input `c` (an array)
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun dippr101(c: FloatArray, t: Float): Float = ChemProps.dippr101(c, t)

/**
 * Calls the C function for Core `dippr_102`; result in caller coefficient units.
 *
 * @param c the input `c` (an array)
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun dippr102(c: DoubleArray, t: Double): Double = ChemProps.dippr102(c, t)

/**
 * Calls the C function for Core `dippr_102`; result in caller coefficient units.
 *
 * @param c the input `c` (an array)
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun dippr102(c: FloatArray, t: Float): Float = ChemProps.dippr102(c, t)

/**
 * Calls the C function for Core `dippr_104`; result in caller coefficient units.
 *
 * @param c the input `c` (an array)
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun dippr104(c: DoubleArray, t: Double): Double = ChemProps.dippr104(c, t)

/**
 * Calls the C function for Core `dippr_104`; result in caller coefficient units.
 *
 * @param c the input `c` (an array)
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun dippr104(c: FloatArray, t: Float): Float = ChemProps.dippr104(c, t)

/**
 * Calls the C function for Core `dippr_105`; result in caller coefficient units.
 *
 * @param c the input `c` (an array)
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun dippr105(c: DoubleArray, t: Double): Double = ChemProps.dippr105(c, t)

/**
 * Calls the C function for Core `dippr_105`; result in caller coefficient units.
 *
 * @param c the input `c` (an array)
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun dippr105(c: FloatArray, t: Float): Float = ChemProps.dippr105(c, t)

/**
 * Calls the C function for Core `dippr_106`; result in caller coefficient units.
 *
 * @param c the input `c` (an array)
 * @param tc the input `tc`
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun dippr106(c: DoubleArray, tc: Double, t: Double): Double = ChemProps.dippr106(c, tc, t)

/**
 * Calls the C function for Core `dippr_106`; result in caller coefficient units.
 *
 * @param c the input `c` (an array)
 * @param tc the input `tc`
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun dippr106(c: FloatArray, tc: Float, t: Float): Float = ChemProps.dippr106(c, tc, t)

/**
 * Calls the C function for Core `dippr_107`; result in caller coefficient units.
 *
 * @param c the input `c` (an array)
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun dippr107(c: DoubleArray, t: Double): Double = ChemProps.dippr107(c, t)

/**
 * Calls the C function for Core `dippr_107`; result in caller coefficient units.
 *
 * @param c the input `c` (an array)
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun dippr107(c: FloatArray, t: Float): Float = ChemProps.dippr107(c, t)

/**
 * Calls the C function for Core `joback_tb`; result in K.
 *
 * @param sum the input `sum`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun jobackTb(sum: Double): Double = ChemProps.jobackTb(sum)

/**
 * Calls the C function for Core `joback_tb`; result in K.
 *
 * @param sum the input `sum`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun jobackTb(sum: Float): Float = ChemProps.jobackTb(sum)

/**
 * Calls the C function for Core `joback_tm`; result in K.
 *
 * @param sum the input `sum`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun jobackTm(sum: Double): Double = ChemProps.jobackTm(sum)

/**
 * Calls the C function for Core `joback_tm`; result in K.
 *
 * @param sum the input `sum`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun jobackTm(sum: Float): Float = ChemProps.jobackTm(sum)

/**
 * Calls the C function for Core `joback_tc`; result in K.
 *
 * @param tb the input `tb`
 * @param sum the input `sum`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun jobackTc(tb: Double, sum: Double): Double = ChemProps.jobackTc(tb, sum)

/**
 * Calls the C function for Core `joback_tc`; result in K.
 *
 * @param tb the input `tb`
 * @param sum the input `sum`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun jobackTc(tb: Float, sum: Float): Float = ChemProps.jobackTc(tb, sum)

/**
 * Calls the C function for Core `joback_pc`; result in Pa.
 *
 * @param atoms the input `atoms`
 * @param sum the input `sum`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun jobackPc(atoms: Double, sum: Double): Double = ChemProps.jobackPc(atoms, sum)

/**
 * Calls the C function for Core `joback_pc`; result in Pa.
 *
 * @param atoms the input `atoms`
 * @param sum the input `sum`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun jobackPc(atoms: Float, sum: Float): Float = ChemProps.jobackPc(atoms, sum)

/**
 * Calls the C function for Core `joback_vc`; result in m^3/mol.
 *
 * @param sum the input `sum`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun jobackVc(sum: Double): Double = ChemProps.jobackVc(sum)

/**
 * Calls the C function for Core `joback_vc`; result in m^3/mol.
 *
 * @param sum the input `sum`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun jobackVc(sum: Float): Float = ChemProps.jobackVc(sum)

/**
 * Calls the C function for Core `joback_hf`; result in J/mol.
 *
 * @param sum the input `sum`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun jobackHf(sum: Double): Double = ChemProps.jobackHf(sum)

/**
 * Calls the C function for Core `joback_hf`; result in J/mol.
 *
 * @param sum the input `sum`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun jobackHf(sum: Float): Float = ChemProps.jobackHf(sum)

/**
 * Calls the C function for Core `joback_gf`; result in J/mol.
 *
 * @param sum the input `sum`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun jobackGf(sum: Double): Double = ChemProps.jobackGf(sum)

/**
 * Calls the C function for Core `joback_gf`; result in J/mol.
 *
 * @param sum the input `sum`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun jobackGf(sum: Float): Float = ChemProps.jobackGf(sum)

/**
 * Calls the C function for Core `joback_hvap`; result in J/mol.
 *
 * @param sum the input `sum`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun jobackHvap(sum: Double): Double = ChemProps.jobackHvap(sum)

/**
 * Calls the C function for Core `joback_hvap`; result in J/mol.
 *
 * @param sum the input `sum`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun jobackHvap(sum: Float): Float = ChemProps.jobackHvap(sum)

/**
 * Calls the C function for Core `joback_hfus`; result in J/mol.
 *
 * @param sum the input `sum`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun jobackHfus(sum: Double): Double = ChemProps.jobackHfus(sum)

/**
 * Calls the C function for Core `joback_hfus`; result in J/mol.
 *
 * @param sum the input `sum`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun jobackHfus(sum: Float): Float = ChemProps.jobackHfus(sum)

/**
 * Calls the C function for Core `joback_cp`; result in J/(mol K).
 *
 * @param sums the input `sums` (an array)
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun jobackCp(sums: DoubleArray, t: Double): Double = ChemProps.jobackCp(sums, t)

/**
 * Calls the C function for Core `joback_cp`; result in J/(mol K).
 *
 * @param sums the input `sums` (an array)
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun jobackCp(sums: FloatArray, t: Float): Float = ChemProps.jobackCp(sums, t)

/**
 * Calls the C function for Core `joback_viscosity`; result in Pa s.
 *
 * @param mw the input `mw`
 * @param sums the input `sums` (an array)
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun jobackViscosity(mw: Double, sums: DoubleArray, t: Double): Double =
    ChemProps.jobackViscosity(mw, sums, t)

/**
 * Calls the C function for Core `joback_viscosity`; result in Pa s.
 *
 * @param mw the input `mw`
 * @param sums the input `sums` (an array)
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun jobackViscosity(mw: Float, sums: FloatArray, t: Float): Float =
    ChemProps.jobackViscosity(mw, sums, t)

/**
 * Calls the C function for Core `lydersen_tc`; result in K.
 *
 * @param tb the input `tb`
 * @param sum the input `sum`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun lydersenTc(tb: Double, sum: Double): Double = ChemProps.lydersenTc(tb, sum)

/**
 * Calls the C function for Core `lydersen_tc`; result in K.
 *
 * @param tb the input `tb`
 * @param sum the input `sum`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun lydersenTc(tb: Float, sum: Float): Float = ChemProps.lydersenTc(tb, sum)

/**
 * Calls the C function for Core `lydersen_pc`; result in Pa.
 *
 * @param mw the input `mw`
 * @param sum the input `sum`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun lydersenPc(mw: Double, sum: Double): Double = ChemProps.lydersenPc(mw, sum)

/**
 * Calls the C function for Core `lydersen_pc`; result in Pa.
 *
 * @param mw the input `mw`
 * @param sum the input `sum`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun lydersenPc(mw: Float, sum: Float): Float = ChemProps.lydersenPc(mw, sum)

/**
 * Calls the C function for Core `lydersen_vc`; result in m^3/mol.
 *
 * @param sum the input `sum`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun lydersenVc(sum: Double): Double = ChemProps.lydersenVc(sum)

/**
 * Calls the C function for Core `lydersen_vc`; result in m^3/mol.
 *
 * @param sum the input `sum`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun lydersenVc(sum: Float): Float = ChemProps.lydersenVc(sum)

/**
 * Calls the C function for Core `nasa7_cp_r`; result dimensionless.
 *
 * @param a the input `a` (an array)
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun nasa7CpR(a: DoubleArray, t: Double): Double = ChemProps.nasa7CpR(a, t)

/**
 * Calls the C function for Core `nasa7_cp_r`; result dimensionless.
 *
 * @param a the input `a` (an array)
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun nasa7CpR(a: FloatArray, t: Float): Float = ChemProps.nasa7CpR(a, t)

/**
 * Calls the C function for Core `nasa7_h_rt`; result dimensionless.
 *
 * @param a the input `a` (an array)
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun nasa7HRt(a: DoubleArray, t: Double): Double = ChemProps.nasa7HRt(a, t)

/**
 * Calls the C function for Core `nasa7_h_rt`; result dimensionless.
 *
 * @param a the input `a` (an array)
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun nasa7HRt(a: FloatArray, t: Float): Float = ChemProps.nasa7HRt(a, t)

/**
 * Calls the C function for Core `nasa7_s_r`; result dimensionless.
 *
 * @param a the input `a` (an array)
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun nasa7SR(a: DoubleArray, t: Double): Double = ChemProps.nasa7SR(a, t)

/**
 * Calls the C function for Core `nasa7_s_r`; result dimensionless.
 *
 * @param a the input `a` (an array)
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun nasa7SR(a: FloatArray, t: Float): Float = ChemProps.nasa7SR(a, t)

/**
 * Calls the C function for Core `nasa9_cp_r`; result dimensionless.
 *
 * @param a the input `a` (an array)
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun nasa9CpR(a: DoubleArray, t: Double): Double = ChemProps.nasa9CpR(a, t)

/**
 * Calls the C function for Core `nasa9_cp_r`; result dimensionless.
 *
 * @param a the input `a` (an array)
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun nasa9CpR(a: FloatArray, t: Float): Float = ChemProps.nasa9CpR(a, t)

/**
 * Calls the C function for Core `nasa9_h_rt`; result dimensionless.
 *
 * @param a the input `a` (an array)
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun nasa9HRt(a: DoubleArray, t: Double): Double = ChemProps.nasa9HRt(a, t)

/**
 * Calls the C function for Core `nasa9_h_rt`; result dimensionless.
 *
 * @param a the input `a` (an array)
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun nasa9HRt(a: FloatArray, t: Float): Float = ChemProps.nasa9HRt(a, t)

/**
 * Calls the C function for Core `nasa9_s_r`; result dimensionless.
 *
 * @param a the input `a` (an array)
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun nasa9SR(a: DoubleArray, t: Double): Double = ChemProps.nasa9SR(a, t)

/**
 * Calls the C function for Core `nasa9_s_r`; result dimensionless.
 *
 * @param a the input `a` (an array)
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun nasa9SR(a: FloatArray, t: Float): Float = ChemProps.nasa9SR(a, t)

/**
 * Calls the C function for Core `shomate_cp`; result in J/(mol K).
 *
 * @param c the input `c` (an array)
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun shomateCp(c: DoubleArray, t: Double): Double = ChemProps.shomateCp(c, t)

/**
 * Calls the C function for Core `shomate_cp`; result in J/(mol K).
 *
 * @param c the input `c` (an array)
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun shomateCp(c: FloatArray, t: Float): Float = ChemProps.shomateCp(c, t)

/**
 * Calls the C function for Core `shomate_enthalpy`; result in kJ/mol.
 *
 * @param c the input `c` (an array)
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun shomateEnthalpy(c: DoubleArray, t: Double): Double = ChemProps.shomateEnthalpy(c, t)

/**
 * Calls the C function for Core `shomate_enthalpy`; result in kJ/mol.
 *
 * @param c the input `c` (an array)
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun shomateEnthalpy(c: FloatArray, t: Float): Float = ChemProps.shomateEnthalpy(c, t)

/**
 * Calls the C function for Core `shomate_entropy`; result in J/(mol K).
 *
 * @param c the input `c` (an array)
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun shomateEntropy(c: DoubleArray, t: Double): Double = ChemProps.shomateEntropy(c, t)

/**
 * Calls the C function for Core `shomate_entropy`; result in J/(mol K).
 *
 * @param c the input `c` (an array)
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun shomateEntropy(c: FloatArray, t: Float): Float = ChemProps.shomateEntropy(c, t)

/**
 * Calls the C function for Core `letsou_stiel_viscosity`; result in Pa s.
 *
 * @param tc the input `tc`
 * @param pc the input `pc`
 * @param omega the input `omega`
 * @param mw the input `mw`
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun letsouStielViscosity(tc: Double, pc: Double, omega: Double, mw: Double, t: Double): Double =
    ChemProps.letsouStielViscosity(tc, pc, omega, mw, t)

/**
 * Calls the C function for Core `letsou_stiel_viscosity`; result in Pa s.
 *
 * @param tc the input `tc`
 * @param pc the input `pc`
 * @param omega the input `omega`
 * @param mw the input `mw`
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun letsouStielViscosity(tc: Float, pc: Float, omega: Float, mw: Float, t: Float): Float =
    ChemProps.letsouStielViscosity(tc, pc, omega, mw, t)

/**
 * Calls the C function for Core `chapman_enskog_viscosity`; result in Pa s.
 *
 * @param mw the input `mw`
 * @param sigma the input `sigma`
 * @param epsK the input `eps_k`
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun chapmanEnskogViscosity(mw: Double, sigma: Double, epsK: Double, t: Double): Double =
    ChemProps.chapmanEnskogViscosity(mw, sigma, epsK, t)

/**
 * Calls the C function for Core `chapman_enskog_viscosity`; result in Pa s.
 *
 * @param mw the input `mw`
 * @param sigma the input `sigma`
 * @param epsK the input `eps_k`
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun chapmanEnskogViscosity(mw: Float, sigma: Float, epsK: Float, t: Float): Float =
    ChemProps.chapmanEnskogViscosity(mw, sigma, epsK, t)

/**
 * Calls the C function for Core `sato_riedel_conductivity`; result in W/(m K).
 *
 * @param tc the input `tc`
 * @param tb the input `tb`
 * @param mw the input `mw`
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun satoRiedelConductivity(tc: Double, tb: Double, mw: Double, t: Double): Double =
    ChemProps.satoRiedelConductivity(tc, tb, mw, t)

/**
 * Calls the C function for Core `sato_riedel_conductivity`; result in W/(m K).
 *
 * @param tc the input `tc`
 * @param tb the input `tb`
 * @param mw the input `mw`
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun satoRiedelConductivity(tc: Float, tb: Float, mw: Float, t: Float): Float =
    ChemProps.satoRiedelConductivity(tc, tb, mw, t)

/**
 * Calls the C function for Core `eucken_conductivity`; result in W/(m K).
 *
 * @param mw the input `mw`
 * @param cv the input `cv`
 * @param eta the input `eta`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun euckenConductivity(mw: Double, cv: Double, eta: Double): Double =
    ChemProps.euckenConductivity(mw, cv, eta)

/**
 * Calls the C function for Core `eucken_conductivity`; result in W/(m K).
 *
 * @param mw the input `mw`
 * @param cv the input `cv`
 * @param eta the input `eta`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun euckenConductivity(mw: Float, cv: Float, eta: Float): Float =
    ChemProps.euckenConductivity(mw, cv, eta)

/**
 * Calls the C function for Core `eucken_modified_conductivity`; result in W/(m K).
 *
 * @param mw the input `mw`
 * @param cv the input `cv`
 * @param eta the input `eta`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun euckenModifiedConductivity(mw: Double, cv: Double, eta: Double): Double =
    ChemProps.euckenModifiedConductivity(mw, cv, eta)

/**
 * Calls the C function for Core `eucken_modified_conductivity`; result in W/(m K).
 *
 * @param mw the input `mw`
 * @param cv the input `cv`
 * @param eta the input `eta`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun euckenModifiedConductivity(mw: Float, cv: Float, eta: Float): Float =
    ChemProps.euckenModifiedConductivity(mw, cv, eta)

/**
 * Calls the C function for Core `antoine_pressure`; result in Pa.
 *
 * @param a the input `a`
 * @param b the input `b`
 * @param c the input `c`
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun antoinePressure(a: Double, b: Double, c: Double, t: Double): Double =
    ChemProps.antoinePressure(a, b, c, t)

/**
 * Calls the C function for Core `antoine_pressure`; result in Pa.
 *
 * @param a the input `a`
 * @param b the input `b`
 * @param c the input `c`
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun antoinePressure(a: Float, b: Float, c: Float, t: Float): Float =
    ChemProps.antoinePressure(a, b, c, t)

/**
 * Calls the C function for Core `antoine_temperature`; result in K.
 *
 * @param a the input `a`
 * @param b the input `b`
 * @param c the input `c`
 * @param p the input `p`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun antoineTemperature(a: Double, b: Double, c: Double, p: Double): Double =
    ChemProps.antoineTemperature(a, b, c, p)

/**
 * Calls the C function for Core `antoine_temperature`; result in K.
 *
 * @param a the input `a`
 * @param b the input `b`
 * @param c the input `c`
 * @param p the input `p`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun antoineTemperature(a: Float, b: Float, c: Float, p: Float): Float =
    ChemProps.antoineTemperature(a, b, c, p)

/**
 * Calls the C function for Core `wagner_pressure`; result in Pa.
 *
 * @param coef the input `coef` (an array)
 * @param tc the input `tc`
 * @param pc the input `pc`
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun wagnerPressure(coef: DoubleArray, tc: Double, pc: Double, t: Double): Double =
    ChemProps.wagnerPressure(coef, tc, pc, t)

/**
 * Calls the C function for Core `wagner_pressure`; result in Pa.
 *
 * @param coef the input `coef` (an array)
 * @param tc the input `tc`
 * @param pc the input `pc`
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun wagnerPressure(coef: FloatArray, tc: Float, pc: Float, t: Float): Float =
    ChemProps.wagnerPressure(coef, tc, pc, t)

/**
 * Calls the C function for Core `wagner36_pressure`; result in Pa.
 *
 * @param coef the input `coef` (an array)
 * @param tc the input `tc`
 * @param pc the input `pc`
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun wagner36Pressure(coef: DoubleArray, tc: Double, pc: Double, t: Double): Double =
    ChemProps.wagner36Pressure(coef, tc, pc, t)

/**
 * Calls the C function for Core `wagner36_pressure`; result in Pa.
 *
 * @param coef the input `coef` (an array)
 * @param tc the input `tc`
 * @param pc the input `pc`
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun wagner36Pressure(coef: FloatArray, tc: Float, pc: Float, t: Float): Float =
    ChemProps.wagner36Pressure(coef, tc, pc, t)

/**
 * Calls the C function for Core `lee_kesler_pressure`; result in Pa.
 *
 * @param tc the input `tc`
 * @param pc the input `pc`
 * @param omega the input `omega`
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun leeKeslerPressure(tc: Double, pc: Double, omega: Double, t: Double): Double =
    ChemProps.leeKeslerPressure(tc, pc, omega, t)

/**
 * Calls the C function for Core `lee_kesler_pressure`; result in Pa.
 *
 * @param tc the input `tc`
 * @param pc the input `pc`
 * @param omega the input `omega`
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun leeKeslerPressure(tc: Float, pc: Float, omega: Float, t: Float): Float =
    ChemProps.leeKeslerPressure(tc, pc, omega, t)

/**
 * Calls the C function for Core `ambrose_walton_pressure`; result in Pa.
 *
 * @param tc the input `tc`
 * @param pc the input `pc`
 * @param omega the input `omega`
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun ambroseWaltonPressure(tc: Double, pc: Double, omega: Double, t: Double): Double =
    ChemProps.ambroseWaltonPressure(tc, pc, omega, t)

/**
 * Calls the C function for Core `ambrose_walton_pressure`; result in Pa.
 *
 * @param tc the input `tc`
 * @param pc the input `pc`
 * @param omega the input `omega`
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun ambroseWaltonPressure(tc: Float, pc: Float, omega: Float, t: Float): Float =
    ChemProps.ambroseWaltonPressure(tc, pc, omega, t)

/**
 * Calls the C function for Core `acentric_factor`; result dimensionless.
 *
 * @param pc the input `pc`
 * @param psat the input `psat`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun acentricFactor(pc: Double, psat: Double): Double = ChemProps.acentricFactor(pc, psat)

/**
 * Calls the C function for Core `acentric_factor`; result dimensionless.
 *
 * @param pc the input `pc`
 * @param psat the input `psat`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun acentricFactor(pc: Float, psat: Float): Float = ChemProps.acentricFactor(pc, psat)

/**
 * Calls the C function for Core `lee_kesler_acentric`; result dimensionless.
 *
 * @param tc the input `tc`
 * @param pc the input `pc`
 * @param tb the input `tb`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun leeKeslerAcentric(tc: Double, pc: Double, tb: Double): Double =
    ChemProps.leeKeslerAcentric(tc, pc, tb)

/**
 * Calls the C function for Core `lee_kesler_acentric`; result dimensionless.
 *
 * @param tc the input `tc`
 * @param pc the input `pc`
 * @param tb the input `tb`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun leeKeslerAcentric(tc: Float, pc: Float, tb: Float): Float =
    ChemProps.leeKeslerAcentric(tc, pc, tb)

/**
 * Calls the C function for Core `watson_enthalpy`; result in the unit of `h_ref`.
 *
 * @param tc the input `tc`
 * @param tRef the input `t_ref`
 * @param hRef the input `h_ref`
 * @param n the input `n`
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun watsonEnthalpy(tc: Double, tRef: Double, hRef: Double, n: Double, t: Double): Double =
    ChemProps.watsonEnthalpy(tc, tRef, hRef, n, t)

/**
 * Calls the C function for Core `watson_enthalpy`; result in the unit of `h_ref`.
 *
 * @param tc the input `tc`
 * @param tRef the input `t_ref`
 * @param hRef the input `h_ref`
 * @param n the input `n`
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun watsonEnthalpy(tc: Float, tRef: Float, hRef: Float, n: Float, t: Float): Float =
    ChemProps.watsonEnthalpy(tc, tRef, hRef, n, t)

/**
 * Calls the C function for Core `pitzer_enthalpy`; result in J/mol.
 *
 * @param tc the input `tc`
 * @param omega the input `omega`
 * @param t the input `t`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun pitzerEnthalpy(tc: Double, omega: Double, t: Double): Double =
    ChemProps.pitzerEnthalpy(tc, omega, t)

/**
 * Calls the C function for Core `pitzer_enthalpy`; result in J/mol.
 *
 * @param tc the input `tc`
 * @param omega the input `omega`
 * @param t the input `t`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun pitzerEnthalpy(tc: Float, omega: Float, t: Float): Float =
    ChemProps.pitzerEnthalpy(tc, omega, t)

/**
 * Calls the C function for Core `riedel_enthalpy`; result in J/mol.
 *
 * @param tc the input `tc`
 * @param pc the input `pc`
 * @param tb the input `tb`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun riedelEnthalpy(tc: Double, pc: Double, tb: Double): Double =
    ChemProps.riedelEnthalpy(tc, pc, tb)

/**
 * Calls the C function for Core `riedel_enthalpy`; result in J/mol.
 *
 * @param tc the input `tc`
 * @param pc the input `pc`
 * @param tb the input `tb`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun riedelEnthalpy(tc: Float, pc: Float, tb: Float): Float = ChemProps.riedelEnthalpy(tc, pc, tb)

/**
 * Calls the C function for Core `chen_enthalpy`; result in J/mol.
 *
 * @param tc the input `tc`
 * @param pc the input `pc`
 * @param tb the input `tb`
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun chenEnthalpy(tc: Double, pc: Double, tb: Double): Double = ChemProps.chenEnthalpy(tc, pc, tb)

/**
 * Calls the C function for Core `chen_enthalpy`; result in J/mol.
 *
 * @param tc the input `tc`
 * @param pc the input `pc`
 * @param tb the input `tb`
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 */
fun chenEnthalpy(tc: Float, pc: Float, tb: Float): Float = ChemProps.chenEnthalpy(tc, pc, tb)

/**
 * Calls the C function for Core `group_sum`; result in caller contribution units.
 *
 * @param counts the input `counts` (an array)
 * @param values the input `values` (an array)
 * @return the result as `double`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun groupSum(counts: DoubleArray, values: DoubleArray): Double = ChemProps.groupSum(counts, values)

/**
 * Calls the C function for Core `group_sum`; result in caller contribution units.
 *
 * @param counts the input `counts` (an array)
 * @param values the input `values` (an array)
 * @return the result as `float`
 * @throws ChempropsException when the C library rejects an input or has no value
 * @throws IllegalArgumentException when an array has the wrong length
 */
fun groupSum(counts: FloatArray, values: FloatArray): Float = ChemProps.groupSum(counts, values)

/**
 * Calls `wagner_temperature`; result in K.
 * @param coef the coef input array
 * @param tc the tc input
 * @param pc the pc input
 * @param p the p input
 * @param tLo the t_lo input
 * @param tHi the t_hi input
 * @return the double result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun wagnerTemperature(coef: DoubleArray, tc: Double, pc: Double, p: Double, tLo: Double, tHi: Double): Double =
    ChemProps.wagnerTemperature(coef, tc, pc, p, tLo, tHi)

/**
 * Calls `wagner_temperature`; result in K.
 * @param coef the coef input array
 * @param tc the tc input
 * @param pc the pc input
 * @param p the p input
 * @param tLo the t_lo input
 * @param tHi the t_hi input
 * @return the float result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun wagnerTemperature(coef: FloatArray, tc: Float, pc: Float, p: Float, tLo: Float, tHi: Float): Float =
    ChemProps.wagnerTemperature(coef, tc, pc, p, tLo, tHi)

/**
 * Calls `wagner36_temperature`; result in K.
 * @param coef the coef input array
 * @param tc the tc input
 * @param pc the pc input
 * @param p the p input
 * @param tLo the t_lo input
 * @param tHi the t_hi input
 * @return the double result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun wagner36Temperature(coef: DoubleArray, tc: Double, pc: Double, p: Double, tLo: Double, tHi: Double): Double =
    ChemProps.wagner36Temperature(coef, tc, pc, p, tLo, tHi)

/**
 * Calls `wagner36_temperature`; result in K.
 * @param coef the coef input array
 * @param tc the tc input
 * @param pc the pc input
 * @param p the p input
 * @param tLo the t_lo input
 * @param tHi the t_hi input
 * @return the float result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun wagner36Temperature(coef: FloatArray, tc: Float, pc: Float, p: Float, tLo: Float, tHi: Float): Float =
    ChemProps.wagner36Temperature(coef, tc, pc, p, tLo, tHi)

/**
 * Calls `dippr_100_temperature`; result in K.
 * @param c the c input array
 * @param y the y input
 * @param tLo the t_lo input
 * @param tHi the t_hi input
 * @return the double result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun dippr100Temperature(c: DoubleArray, y: Double, tLo: Double, tHi: Double): Double =
    ChemProps.dippr100Temperature(c, y, tLo, tHi)

/**
 * Calls `dippr_100_temperature`; result in K.
 * @param c the c input array
 * @param y the y input
 * @param tLo the t_lo input
 * @param tHi the t_hi input
 * @return the float result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun dippr100Temperature(c: FloatArray, y: Float, tLo: Float, tHi: Float): Float =
    ChemProps.dippr100Temperature(c, y, tLo, tHi)

/**
 * Calls `dippr_101_temperature`; result in K.
 * @param c the c input array
 * @param y the y input
 * @param tLo the t_lo input
 * @param tHi the t_hi input
 * @return the double result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun dippr101Temperature(c: DoubleArray, y: Double, tLo: Double, tHi: Double): Double =
    ChemProps.dippr101Temperature(c, y, tLo, tHi)

/**
 * Calls `dippr_101_temperature`; result in K.
 * @param c the c input array
 * @param y the y input
 * @param tLo the t_lo input
 * @param tHi the t_hi input
 * @return the float result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun dippr101Temperature(c: FloatArray, y: Float, tLo: Float, tHi: Float): Float =
    ChemProps.dippr101Temperature(c, y, tLo, tHi)

/**
 * Calls `dippr_102_temperature`; result in K.
 * @param c the c input array
 * @param y the y input
 * @param tLo the t_lo input
 * @param tHi the t_hi input
 * @return the double result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun dippr102Temperature(c: DoubleArray, y: Double, tLo: Double, tHi: Double): Double =
    ChemProps.dippr102Temperature(c, y, tLo, tHi)

/**
 * Calls `dippr_102_temperature`; result in K.
 * @param c the c input array
 * @param y the y input
 * @param tLo the t_lo input
 * @param tHi the t_hi input
 * @return the float result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun dippr102Temperature(c: FloatArray, y: Float, tLo: Float, tHi: Float): Float =
    ChemProps.dippr102Temperature(c, y, tLo, tHi)

/**
 * Calls `dippr_104_temperature`; result in K.
 * @param c the c input array
 * @param y the y input
 * @param tLo the t_lo input
 * @param tHi the t_hi input
 * @return the double result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun dippr104Temperature(c: DoubleArray, y: Double, tLo: Double, tHi: Double): Double =
    ChemProps.dippr104Temperature(c, y, tLo, tHi)

/**
 * Calls `dippr_104_temperature`; result in K.
 * @param c the c input array
 * @param y the y input
 * @param tLo the t_lo input
 * @param tHi the t_hi input
 * @return the float result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun dippr104Temperature(c: FloatArray, y: Float, tLo: Float, tHi: Float): Float =
    ChemProps.dippr104Temperature(c, y, tLo, tHi)

/**
 * Calls `dippr_105_temperature`; result in K.
 * @param c the c input array
 * @param y the y input
 * @param tLo the t_lo input
 * @param tHi the t_hi input
 * @return the double result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun dippr105Temperature(c: DoubleArray, y: Double, tLo: Double, tHi: Double): Double =
    ChemProps.dippr105Temperature(c, y, tLo, tHi)

/**
 * Calls `dippr_105_temperature`; result in K.
 * @param c the c input array
 * @param y the y input
 * @param tLo the t_lo input
 * @param tHi the t_hi input
 * @return the float result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun dippr105Temperature(c: FloatArray, y: Float, tLo: Float, tHi: Float): Float =
    ChemProps.dippr105Temperature(c, y, tLo, tHi)

/**
 * Calls `dippr_106_temperature`; result in K.
 * @param c the c input array
 * @param tc the tc input
 * @param y the y input
 * @param tLo the t_lo input
 * @param tHi the t_hi input
 * @return the double result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun dippr106Temperature(c: DoubleArray, tc: Double, y: Double, tLo: Double, tHi: Double): Double =
    ChemProps.dippr106Temperature(c, tc, y, tLo, tHi)

/**
 * Calls `dippr_106_temperature`; result in K.
 * @param c the c input array
 * @param tc the tc input
 * @param y the y input
 * @param tLo the t_lo input
 * @param tHi the t_hi input
 * @return the float result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun dippr106Temperature(c: FloatArray, tc: Float, y: Float, tLo: Float, tHi: Float): Float =
    ChemProps.dippr106Temperature(c, tc, y, tLo, tHi)

/**
 * Calls `dippr_107_temperature`; result in K.
 * @param c the c input array
 * @param y the y input
 * @param tLo the t_lo input
 * @param tHi the t_hi input
 * @return the double result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun dippr107Temperature(c: DoubleArray, y: Double, tLo: Double, tHi: Double): Double =
    ChemProps.dippr107Temperature(c, y, tLo, tHi)

/**
 * Calls `dippr_107_temperature`; result in K.
 * @param c the c input array
 * @param y the y input
 * @param tLo the t_lo input
 * @param tHi the t_hi input
 * @return the float result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun dippr107Temperature(c: FloatArray, y: Float, tLo: Float, tHi: Float): Float =
    ChemProps.dippr107Temperature(c, y, tLo, tHi)

/**
 * Calls `kay_tc`; result in K.
 * @param x the x input array
 * @param tc the tc input array
 * @return the double result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun kayTc(x: DoubleArray, tc: DoubleArray): Double = ChemProps.kayTc(x, tc)

/**
 * Calls `kay_tc`; result in K.
 * @param x the x input array
 * @param tc the tc input array
 * @return the float result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun kayTc(x: FloatArray, tc: FloatArray): Float = ChemProps.kayTc(x, tc)

/**
 * Calls `kay_pc`; result in caller input units.
 * @param x the x input array
 * @param pc the pc input array
 * @return the double result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun kayPc(x: DoubleArray, pc: DoubleArray): Double = ChemProps.kayPc(x, pc)

/**
 * Calls `kay_pc`; result in caller input units.
 * @param x the x input array
 * @param pc the pc input array
 * @return the float result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun kayPc(x: FloatArray, pc: FloatArray): Float = ChemProps.kayPc(x, pc)

/**
 * Calls `kay_omega`; result in caller input units.
 * @param x the x input array
 * @param omega the omega input array
 * @return the double result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun kayOmega(x: DoubleArray, omega: DoubleArray): Double = ChemProps.kayOmega(x, omega)

/**
 * Calls `kay_omega`; result in caller input units.
 * @param x the x input array
 * @param omega the omega input array
 * @return the float result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun kayOmega(x: FloatArray, omega: FloatArray): Float = ChemProps.kayOmega(x, omega)

/**
 * Calls `lorentz_sigma`; result in caller input units.
 * @param sigmaI the sigma_i input
 * @param sigmaJ the sigma_j input
 * @return the double result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun lorentzSigma(sigmaI: Double, sigmaJ: Double): Double = ChemProps.lorentzSigma(sigmaI, sigmaJ)

/**
 * Calls `lorentz_sigma`; result in caller input units.
 * @param sigmaI the sigma_i input
 * @param sigmaJ the sigma_j input
 * @return the float result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun lorentzSigma(sigmaI: Float, sigmaJ: Float): Float = ChemProps.lorentzSigma(sigmaI, sigmaJ)

/**
 * Calls `berthelot_epsilon`; result in caller input units.
 * @param epsI the eps_i input
 * @param epsJ the eps_j input
 * @param kIj the k_ij input
 * @return the double result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun berthelotEpsilon(epsI: Double, epsJ: Double, kIj: Double): Double =
    ChemProps.berthelotEpsilon(epsI, epsJ, kIj)

/**
 * Calls `berthelot_epsilon`; result in caller input units.
 * @param epsI the eps_i input
 * @param epsJ the eps_j input
 * @param kIj the k_ij input
 * @return the float result
 * @throws ChempropsException when an input is invalid or no value exists
 */
fun berthelotEpsilon(epsI: Float, epsJ: Float, kIj: Float): Float =
    ChemProps.berthelotEpsilon(epsI, epsJ, kIj)

/**
 * Propagates standard deviations through `cg_tc` with the C function `rm_chemprops_cg_tc_propagate`.
 *
 * @param x the 1 input values, in the order sum
 * @param u the 1 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun cgTcPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.cgTcPropagate(x, u, r)

/**
 * Propagates standard deviations through `cg_pc` with the C function `rm_chemprops_cg_pc_propagate`.
 *
 * @param x the 1 input values, in the order sum
 * @param u the 1 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun cgPcPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.cgPcPropagate(x, u, r)

/**
 * Propagates standard deviations through `cg_vc` with the C function `rm_chemprops_cg_vc_propagate`.
 *
 * @param x the 1 input values, in the order sum
 * @param u the 1 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun cgVcPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.cgVcPropagate(x, u, r)

/**
 * Propagates standard deviations through `cg_tb` with the C function `rm_chemprops_cg_tb_propagate`.
 *
 * @param x the 1 input values, in the order sum
 * @param u the 1 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun cgTbPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.cgTbPropagate(x, u, r)

/**
 * Propagates standard deviations through `cg_tm` with the C function `rm_chemprops_cg_tm_propagate`.
 *
 * @param x the 1 input values, in the order sum
 * @param u the 1 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun cgTmPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.cgTmPropagate(x, u, r)

/**
 * Propagates standard deviations through `cg_omega` with the C function `rm_chemprops_cg_omega_propagate`.
 *
 * @param x the 1 input values, in the order sum
 * @param u the 1 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun cgOmegaPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.cgOmegaPropagate(x, u, r)

/**
 * Propagates standard deviations through `rackett_volume` with the C function `rm_chemprops_rackett_volume_propagate`.
 *
 * @param x the 4 input values, in the order tc, pc, zra, t
 * @param u the 4 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun rackettVolumePropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.rackettVolumePropagate(x, u, r)

/**
 * Propagates standard deviations through `rackett_volume_ref` with the C function `rm_chemprops_rackett_volume_ref_propagate`.
 *
 * @param x the 5 input values, in the order tc, zra, tRef, vRef, t
 * @param u the 5 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun rackettVolumeRefPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.rackettVolumeRefPropagate(x, u, r)

/**
 * Propagates standard deviations through `costald_volume` with the C function `rm_chemprops_costald_volume_propagate`.
 *
 * @param x the 4 input values, in the order tc, vStar, omega, t
 * @param u the 4 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun costaldVolumePropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.costaldVolumePropagate(x, u, r)

/**
 * Propagates standard deviations through `joback_tb` with the C function `rm_chemprops_joback_tb_propagate`.
 *
 * @param x the 1 input values, in the order sum
 * @param u the 1 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun jobackTbPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.jobackTbPropagate(x, u, r)

/**
 * Propagates standard deviations through `joback_tm` with the C function `rm_chemprops_joback_tm_propagate`.
 *
 * @param x the 1 input values, in the order sum
 * @param u the 1 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun jobackTmPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.jobackTmPropagate(x, u, r)

/**
 * Propagates standard deviations through `joback_tc` with the C function `rm_chemprops_joback_tc_propagate`.
 *
 * @param x the 2 input values, in the order tb, sum
 * @param u the 2 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun jobackTcPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.jobackTcPropagate(x, u, r)

/**
 * Propagates standard deviations through `joback_pc` with the C function `rm_chemprops_joback_pc_propagate`.
 *
 * @param x the 2 input values, in the order atoms, sum
 * @param u the 2 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun jobackPcPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.jobackPcPropagate(x, u, r)

/**
 * Propagates standard deviations through `joback_vc` with the C function `rm_chemprops_joback_vc_propagate`.
 *
 * @param x the 1 input values, in the order sum
 * @param u the 1 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun jobackVcPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.jobackVcPropagate(x, u, r)

/**
 * Propagates standard deviations through `joback_hf` with the C function `rm_chemprops_joback_hf_propagate`.
 *
 * @param x the 1 input values, in the order sum
 * @param u the 1 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun jobackHfPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.jobackHfPropagate(x, u, r)

/**
 * Propagates standard deviations through `joback_gf` with the C function `rm_chemprops_joback_gf_propagate`.
 *
 * @param x the 1 input values, in the order sum
 * @param u the 1 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun jobackGfPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.jobackGfPropagate(x, u, r)

/**
 * Propagates standard deviations through `joback_hvap` with the C function `rm_chemprops_joback_hvap_propagate`.
 *
 * @param x the 1 input values, in the order sum
 * @param u the 1 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun jobackHvapPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.jobackHvapPropagate(x, u, r)

/**
 * Propagates standard deviations through `joback_hfus` with the C function `rm_chemprops_joback_hfus_propagate`.
 *
 * @param x the 1 input values, in the order sum
 * @param u the 1 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun jobackHfusPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.jobackHfusPropagate(x, u, r)

/**
 * Propagates standard deviations through `lydersen_tc` with the C function `rm_chemprops_lydersen_tc_propagate`.
 *
 * @param x the 2 input values, in the order tb, sum
 * @param u the 2 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun lydersenTcPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.lydersenTcPropagate(x, u, r)

/**
 * Propagates standard deviations through `lydersen_pc` with the C function `rm_chemprops_lydersen_pc_propagate`.
 *
 * @param x the 2 input values, in the order mw, sum
 * @param u the 2 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun lydersenPcPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.lydersenPcPropagate(x, u, r)

/**
 * Propagates standard deviations through `lydersen_vc` with the C function `rm_chemprops_lydersen_vc_propagate`.
 *
 * @param x the 1 input values, in the order sum
 * @param u the 1 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun lydersenVcPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.lydersenVcPropagate(x, u, r)

/**
 * Propagates standard deviations through `letsou_stiel_viscosity` with the C function `rm_chemprops_letsou_stiel_viscosity_propagate`.
 *
 * @param x the 5 input values, in the order tc, pc, omega, mw, t
 * @param u the 5 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun letsouStielViscosityPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.letsouStielViscosityPropagate(x, u, r)

/**
 * Propagates standard deviations through `chapman_enskog_viscosity` with the C function `rm_chemprops_chapman_enskog_viscosity_propagate`.
 *
 * @param x the 4 input values, in the order mw, sigma, epsK, t
 * @param u the 4 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun chapmanEnskogViscosityPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.chapmanEnskogViscosityPropagate(x, u, r)

/**
 * Propagates standard deviations through `sato_riedel_conductivity` with the C function `rm_chemprops_sato_riedel_conductivity_propagate`.
 *
 * @param x the 4 input values, in the order tc, tb, mw, t
 * @param u the 4 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun satoRiedelConductivityPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.satoRiedelConductivityPropagate(x, u, r)

/**
 * Propagates standard deviations through `eucken_conductivity` with the C function `rm_chemprops_eucken_conductivity_propagate`.
 *
 * @param x the 3 input values, in the order mw, cv, eta
 * @param u the 3 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun euckenConductivityPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.euckenConductivityPropagate(x, u, r)

/**
 * Propagates standard deviations through `eucken_modified_conductivity` with the C function `rm_chemprops_eucken_modified_conductivity_propagate`.
 *
 * @param x the 3 input values, in the order mw, cv, eta
 * @param u the 3 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun euckenModifiedConductivityPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.euckenModifiedConductivityPropagate(x, u, r)

/**
 * Propagates standard deviations through `antoine_pressure` with the C function `rm_chemprops_antoine_pressure_propagate`.
 *
 * @param x the 4 input values, in the order a, b, c, t
 * @param u the 4 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun antoinePressurePropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.antoinePressurePropagate(x, u, r)

/**
 * Propagates standard deviations through `antoine_temperature` with the C function `rm_chemprops_antoine_temperature_propagate`.
 *
 * @param x the 4 input values, in the order a, b, c, p
 * @param u the 4 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun antoineTemperaturePropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.antoineTemperaturePropagate(x, u, r)

/**
 * Propagates standard deviations through `lee_kesler_pressure` with the C function `rm_chemprops_lee_kesler_pressure_propagate`.
 *
 * @param x the 4 input values, in the order tc, pc, omega, t
 * @param u the 4 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun leeKeslerPressurePropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.leeKeslerPressurePropagate(x, u, r)

/**
 * Propagates standard deviations through `ambrose_walton_pressure` with the C function `rm_chemprops_ambrose_walton_pressure_propagate`.
 *
 * @param x the 4 input values, in the order tc, pc, omega, t
 * @param u the 4 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun ambroseWaltonPressurePropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.ambroseWaltonPressurePropagate(x, u, r)

/**
 * Propagates standard deviations through `acentric_factor` with the C function `rm_chemprops_acentric_factor_propagate`.
 *
 * @param x the 2 input values, in the order pc, psat
 * @param u the 2 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun acentricFactorPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.acentricFactorPropagate(x, u, r)

/**
 * Propagates standard deviations through `lee_kesler_acentric` with the C function `rm_chemprops_lee_kesler_acentric_propagate`.
 *
 * @param x the 3 input values, in the order tc, pc, tb
 * @param u the 3 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun leeKeslerAcentricPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.leeKeslerAcentricPropagate(x, u, r)

/**
 * Propagates standard deviations through `watson_enthalpy` with the C function `rm_chemprops_watson_enthalpy_propagate`.
 *
 * @param x the 5 input values, in the order tc, tRef, hRef, n, t
 * @param u the 5 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun watsonEnthalpyPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.watsonEnthalpyPropagate(x, u, r)

/**
 * Propagates standard deviations through `pitzer_enthalpy` with the C function `rm_chemprops_pitzer_enthalpy_propagate`.
 *
 * @param x the 3 input values, in the order tc, omega, t
 * @param u the 3 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun pitzerEnthalpyPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.pitzerEnthalpyPropagate(x, u, r)

/**
 * Propagates standard deviations through `riedel_enthalpy` with the C function `rm_chemprops_riedel_enthalpy_propagate`.
 *
 * @param x the 3 input values, in the order tc, pc, tb
 * @param u the 3 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun riedelEnthalpyPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.riedelEnthalpyPropagate(x, u, r)

/**
 * Propagates standard deviations through `chen_enthalpy` with the C function `rm_chemprops_chen_enthalpy_propagate`.
 *
 * @param x the 3 input values, in the order tc, pc, tb
 * @param u the 3 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun chenEnthalpyPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.chenEnthalpyPropagate(x, u, r)

/**
 * Propagates standard deviations through `lorentz_sigma` with the C function `rm_chemprops_lorentz_sigma_propagate`.
 *
 * @param x the 2 input values, in the order sigmaI, sigmaJ
 * @param u the 2 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun lorentzSigmaPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.lorentzSigmaPropagate(x, u, r)

/**
 * Propagates standard deviations through `berthelot_epsilon` with the C function `rm_chemprops_berthelot_epsilon_propagate`.
 *
 * @param x the 3 input values, in the order epsI, epsJ, kIj
 * @param u the 3 standard deviations
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun berthelotEpsilonPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.berthelotEpsilonPropagate(x, u, r)

/**
 * Propagates standard deviations through `record_eval` with the C function `rm_chemprops_record_eval_propagate`.
 *
 * @param record a record from [parseRecord]
 * @param x the 1 input value t
 * @param u the 1 standard deviation
 * @param r the row-major correlation matrix, or `null` for independent inputs
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun recordEvalPropagate(record: ChempropsRecord, x: DoubleArray, u: DoubleArray, r: DoubleArray? = null): Propagated =
    ChemProps.recordEvalPropagate(record, x, u, r)

/**
 * Works out `cgTc` with standard deviations.
 *
 * @param sum the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun cgTc(sum: Measured): Propagated = ChemProps.cgTc(sum)

/**
 * Works out `cgPc` with standard deviations.
 *
 * @param sum the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun cgPc(sum: Measured): Propagated = ChemProps.cgPc(sum)

/**
 * Works out `cgVc` with standard deviations.
 *
 * @param sum the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun cgVc(sum: Measured): Propagated = ChemProps.cgVc(sum)

/**
 * Works out `cgTb` with standard deviations.
 *
 * @param sum the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun cgTb(sum: Measured): Propagated = ChemProps.cgTb(sum)

/**
 * Works out `cgTm` with standard deviations.
 *
 * @param sum the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun cgTm(sum: Measured): Propagated = ChemProps.cgTm(sum)

/**
 * Works out `cgOmega` with standard deviations.
 *
 * @param sum the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun cgOmega(sum: Measured): Propagated = ChemProps.cgOmega(sum)

/**
 * Works out `rackettVolume` with standard deviations.
 *
 * @param tc the input; use [Measured.exact] for an exact input
 * @param pc the input; use [Measured.exact] for an exact input
 * @param zra the input; use [Measured.exact] for an exact input
 * @param t the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun rackettVolume(tc: Measured, pc: Measured, zra: Measured, t: Measured): Propagated =
    ChemProps.rackettVolume(tc, pc, zra, t)

/**
 * Works out `rackettVolumeRef` with standard deviations.
 *
 * @param tc the input; use [Measured.exact] for an exact input
 * @param zra the input; use [Measured.exact] for an exact input
 * @param tRef the input; use [Measured.exact] for an exact input
 * @param vRef the input; use [Measured.exact] for an exact input
 * @param t the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun rackettVolumeRef(tc: Measured, zra: Measured, tRef: Measured, vRef: Measured, t: Measured): Propagated =
    ChemProps.rackettVolumeRef(tc, zra, tRef, vRef, t)

/**
 * Works out `costaldVolume` with standard deviations.
 *
 * @param tc the input; use [Measured.exact] for an exact input
 * @param vStar the input; use [Measured.exact] for an exact input
 * @param omega the input; use [Measured.exact] for an exact input
 * @param t the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun costaldVolume(tc: Measured, vStar: Measured, omega: Measured, t: Measured): Propagated =
    ChemProps.costaldVolume(tc, vStar, omega, t)

/**
 * Works out `jobackTb` with standard deviations.
 *
 * @param sum the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun jobackTb(sum: Measured): Propagated = ChemProps.jobackTb(sum)

/**
 * Works out `jobackTm` with standard deviations.
 *
 * @param sum the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun jobackTm(sum: Measured): Propagated = ChemProps.jobackTm(sum)

/**
 * Works out `jobackTc` with standard deviations.
 *
 * @param tb the input; use [Measured.exact] for an exact input
 * @param sum the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun jobackTc(tb: Measured, sum: Measured): Propagated = ChemProps.jobackTc(tb, sum)

/**
 * Works out `jobackPc` with standard deviations.
 *
 * @param atoms the input; use [Measured.exact] for an exact input
 * @param sum the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun jobackPc(atoms: Measured, sum: Measured): Propagated = ChemProps.jobackPc(atoms, sum)

/**
 * Works out `jobackVc` with standard deviations.
 *
 * @param sum the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun jobackVc(sum: Measured): Propagated = ChemProps.jobackVc(sum)

/**
 * Works out `jobackHf` with standard deviations.
 *
 * @param sum the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun jobackHf(sum: Measured): Propagated = ChemProps.jobackHf(sum)

/**
 * Works out `jobackGf` with standard deviations.
 *
 * @param sum the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun jobackGf(sum: Measured): Propagated = ChemProps.jobackGf(sum)

/**
 * Works out `jobackHvap` with standard deviations.
 *
 * @param sum the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun jobackHvap(sum: Measured): Propagated = ChemProps.jobackHvap(sum)

/**
 * Works out `jobackHfus` with standard deviations.
 *
 * @param sum the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun jobackHfus(sum: Measured): Propagated = ChemProps.jobackHfus(sum)

/**
 * Works out `lydersenTc` with standard deviations.
 *
 * @param tb the input; use [Measured.exact] for an exact input
 * @param sum the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun lydersenTc(tb: Measured, sum: Measured): Propagated = ChemProps.lydersenTc(tb, sum)

/**
 * Works out `lydersenPc` with standard deviations.
 *
 * @param mw the input; use [Measured.exact] for an exact input
 * @param sum the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun lydersenPc(mw: Measured, sum: Measured): Propagated = ChemProps.lydersenPc(mw, sum)

/**
 * Works out `lydersenVc` with standard deviations.
 *
 * @param sum the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun lydersenVc(sum: Measured): Propagated = ChemProps.lydersenVc(sum)

/**
 * Works out `letsouStielViscosity` with standard deviations.
 *
 * @param tc the input; use [Measured.exact] for an exact input
 * @param pc the input; use [Measured.exact] for an exact input
 * @param omega the input; use [Measured.exact] for an exact input
 * @param mw the input; use [Measured.exact] for an exact input
 * @param t the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun letsouStielViscosity(tc: Measured, pc: Measured, omega: Measured, mw: Measured, t: Measured): Propagated =
    ChemProps.letsouStielViscosity(tc, pc, omega, mw, t)

/**
 * Works out `chapmanEnskogViscosity` with standard deviations.
 *
 * @param mw the input; use [Measured.exact] for an exact input
 * @param sigma the input; use [Measured.exact] for an exact input
 * @param epsK the input; use [Measured.exact] for an exact input
 * @param t the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun chapmanEnskogViscosity(mw: Measured, sigma: Measured, epsK: Measured, t: Measured): Propagated =
    ChemProps.chapmanEnskogViscosity(mw, sigma, epsK, t)

/**
 * Works out `satoRiedelConductivity` with standard deviations.
 *
 * @param tc the input; use [Measured.exact] for an exact input
 * @param tb the input; use [Measured.exact] for an exact input
 * @param mw the input; use [Measured.exact] for an exact input
 * @param t the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun satoRiedelConductivity(tc: Measured, tb: Measured, mw: Measured, t: Measured): Propagated =
    ChemProps.satoRiedelConductivity(tc, tb, mw, t)

/**
 * Works out `euckenConductivity` with standard deviations.
 *
 * @param mw the input; use [Measured.exact] for an exact input
 * @param cv the input; use [Measured.exact] for an exact input
 * @param eta the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun euckenConductivity(mw: Measured, cv: Measured, eta: Measured): Propagated =
    ChemProps.euckenConductivity(mw, cv, eta)

/**
 * Works out `euckenModifiedConductivity` with standard deviations.
 *
 * @param mw the input; use [Measured.exact] for an exact input
 * @param cv the input; use [Measured.exact] for an exact input
 * @param eta the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun euckenModifiedConductivity(mw: Measured, cv: Measured, eta: Measured): Propagated =
    ChemProps.euckenModifiedConductivity(mw, cv, eta)

/**
 * Works out `antoinePressure` with standard deviations.
 *
 * @param a the input; use [Measured.exact] for an exact input
 * @param b the input; use [Measured.exact] for an exact input
 * @param c the input; use [Measured.exact] for an exact input
 * @param t the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun antoinePressure(a: Measured, b: Measured, c: Measured, t: Measured): Propagated =
    ChemProps.antoinePressure(a, b, c, t)

/**
 * Works out `antoineTemperature` with standard deviations.
 *
 * @param a the input; use [Measured.exact] for an exact input
 * @param b the input; use [Measured.exact] for an exact input
 * @param c the input; use [Measured.exact] for an exact input
 * @param p the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun antoineTemperature(a: Measured, b: Measured, c: Measured, p: Measured): Propagated =
    ChemProps.antoineTemperature(a, b, c, p)

/**
 * Works out `leeKeslerPressure` with standard deviations.
 *
 * @param tc the input; use [Measured.exact] for an exact input
 * @param pc the input; use [Measured.exact] for an exact input
 * @param omega the input; use [Measured.exact] for an exact input
 * @param t the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun leeKeslerPressure(tc: Measured, pc: Measured, omega: Measured, t: Measured): Propagated =
    ChemProps.leeKeslerPressure(tc, pc, omega, t)

/**
 * Works out `ambroseWaltonPressure` with standard deviations.
 *
 * @param tc the input; use [Measured.exact] for an exact input
 * @param pc the input; use [Measured.exact] for an exact input
 * @param omega the input; use [Measured.exact] for an exact input
 * @param t the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun ambroseWaltonPressure(tc: Measured, pc: Measured, omega: Measured, t: Measured): Propagated =
    ChemProps.ambroseWaltonPressure(tc, pc, omega, t)

/**
 * Works out `acentricFactor` with standard deviations.
 *
 * @param pc the input; use [Measured.exact] for an exact input
 * @param psat the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun acentricFactor(pc: Measured, psat: Measured): Propagated = ChemProps.acentricFactor(pc, psat)

/**
 * Works out `leeKeslerAcentric` with standard deviations.
 *
 * @param tc the input; use [Measured.exact] for an exact input
 * @param pc the input; use [Measured.exact] for an exact input
 * @param tb the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun leeKeslerAcentric(tc: Measured, pc: Measured, tb: Measured): Propagated =
    ChemProps.leeKeslerAcentric(tc, pc, tb)

/**
 * Works out `watsonEnthalpy` with standard deviations.
 *
 * @param tc the input; use [Measured.exact] for an exact input
 * @param tRef the input; use [Measured.exact] for an exact input
 * @param hRef the input; use [Measured.exact] for an exact input
 * @param n the input; use [Measured.exact] for an exact input
 * @param t the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun watsonEnthalpy(tc: Measured, tRef: Measured, hRef: Measured, n: Measured, t: Measured): Propagated =
    ChemProps.watsonEnthalpy(tc, tRef, hRef, n, t)

/**
 * Works out `pitzerEnthalpy` with standard deviations.
 *
 * @param tc the input; use [Measured.exact] for an exact input
 * @param omega the input; use [Measured.exact] for an exact input
 * @param t the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun pitzerEnthalpy(tc: Measured, omega: Measured, t: Measured): Propagated =
    ChemProps.pitzerEnthalpy(tc, omega, t)

/**
 * Works out `riedelEnthalpy` with standard deviations.
 *
 * @param tc the input; use [Measured.exact] for an exact input
 * @param pc the input; use [Measured.exact] for an exact input
 * @param tb the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun riedelEnthalpy(tc: Measured, pc: Measured, tb: Measured): Propagated =
    ChemProps.riedelEnthalpy(tc, pc, tb)

/**
 * Works out `chenEnthalpy` with standard deviations.
 *
 * @param tc the input; use [Measured.exact] for an exact input
 * @param pc the input; use [Measured.exact] for an exact input
 * @param tb the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun chenEnthalpy(tc: Measured, pc: Measured, tb: Measured): Propagated =
    ChemProps.chenEnthalpy(tc, pc, tb)

/**
 * Works out `lorentzSigma` with standard deviations.
 *
 * @param sigmaI the input; use [Measured.exact] for an exact input
 * @param sigmaJ the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun lorentzSigma(sigmaI: Measured, sigmaJ: Measured): Propagated =
    ChemProps.lorentzSigma(sigmaI, sigmaJ)

/**
 * Works out `berthelotEpsilon` with standard deviations.
 *
 * @param epsI the input; use [Measured.exact] for an exact input
 * @param epsJ the input; use [Measured.exact] for an exact input
 * @param kIj the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun berthelotEpsilon(epsI: Measured, epsJ: Measured, kIj: Measured): Propagated =
    ChemProps.berthelotEpsilon(epsI, epsJ, kIj)

/**
 * Works out `recordEval` with standard deviations.
 *
 * @param record the record
 * @param t the input; use [Measured.exact] for an exact input
 * @return the nominal value, standard deviation, gradient and warnings
 * @throws ChempropsException when the C library rejects an input
 */
fun recordEval(record: ChempropsRecord, t: Measured): Propagated = ChemProps.recordEval(record, t)
