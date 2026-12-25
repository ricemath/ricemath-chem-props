package com.ricemath.chemprops;

import java.util.Objects;
import java.util.Optional;
import java.nio.charset.StandardCharsets;

/**
 * Chemical property functions. Each method calls the C library through the Foreign Function and
 * Memory API. A method with {@code double} arguments is the f64 form; the overload with
 * {@code float} arguments is the f32 form. A failure throws {@link ChempropsException}.
 */
public final class ChemProps {
  private ChemProps() {}

  private static void require(Object array, int length, String name) {
    Objects.requireNonNull(array, name);
    int actual = array instanceof double[] d ? d.length : ((float[]) array).length;
    if (actual != length) {
      throw new IllegalArgumentException(name + " needs " + length + " numbers, got " + actual);
    }
  }

  /**
   * Returns the version of the C library.
   *
   * @return the crate version text
   */
  public static String version() {
    return VersionHolder.TEXT;
  }

  /**
   * Checks the syntax of an InChIKey.
   *
   * @param key the text to check
   * @return true when the text has the form of an InChIKey
   */
  public static boolean isInchikey(String key) {
    byte[] bytes = Objects.requireNonNull(key, "key").getBytes(StandardCharsets.UTF_8);
    return (Integer) Native.call("rm_chemprops_is_inchikey", Native.Out.I32, bytes, (long) bytes.length) != 0;
  }

  /**
   * Reads one line of text with the coefficients of one chemical and one property.
   *
   * @param line the text line
   * @return the record, or empty for an empty line or a line that starts with {@code #}
   */
  @SuppressWarnings("unchecked")
  public static Optional<ChempropsRecord> parseRecord(String line) {
    byte[] bytes = Objects.requireNonNull(line, "line").getBytes(StandardCharsets.UTF_8);
    return (Optional<ChempropsRecord>)
        Native.call("rm_chemprops_parse_record", Native.Out.RECORD, bytes, (long) bytes.length);
  }

  /**
   * Works out the property of a record at a temperature (f64 form).
   *
   * @param record a record from {@link #parseRecord(String)}
   * @param t the temperature in K
   * @return the property, in the unit of the coefficients of the record
   * @throws ChempropsException when the C library rejects an input
   */
  public static double recordEval(ChempropsRecord record, double t) {
    return Native.f64("rm_chemprops_record_eval", Objects.requireNonNull(record, "record"), t);
  }

  /**
   * Works out the property of a record at a temperature (f32 form).
   *
   * @param record a record from {@link #parseRecord(String)}
   * @param t the temperature in K
   * @return the property, in the unit of the coefficients of the record
   * @throws ChempropsException when the C library rejects an input
   */
  public static float recordEval(ChempropsRecord record, float t) {
    return Native.f32("rm_chemprops_record_eval_f32", Objects.requireNonNull(record, "record"), t);
  }

  /**
   * Calls the C function for Core {@code cg_tc}; result in K.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double cgTc(double sum) {
    return Native.f64("rm_chemprops_cg_tc", sum);
  }

  /**
   * Calls the C function for Core {@code cg_tc}; result in K.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float cgTc(float sum) {
    return Native.f32("rm_chemprops_cg_tc_f32", sum);
  }

  /**
   * Calls the C function for Core {@code cg_pc}; result in Pa.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double cgPc(double sum) {
    return Native.f64("rm_chemprops_cg_pc", sum);
  }

  /**
   * Calls the C function for Core {@code cg_pc}; result in Pa.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float cgPc(float sum) {
    return Native.f32("rm_chemprops_cg_pc_f32", sum);
  }

  /**
   * Calls the C function for Core {@code cg_vc}; result in m^3/mol.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double cgVc(double sum) {
    return Native.f64("rm_chemprops_cg_vc", sum);
  }

  /**
   * Calls the C function for Core {@code cg_vc}; result in m^3/mol.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float cgVc(float sum) {
    return Native.f32("rm_chemprops_cg_vc_f32", sum);
  }

  /**
   * Calls the C function for Core {@code cg_tb}; result in K.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double cgTb(double sum) {
    return Native.f64("rm_chemprops_cg_tb", sum);
  }

  /**
   * Calls the C function for Core {@code cg_tb}; result in K.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float cgTb(float sum) {
    return Native.f32("rm_chemprops_cg_tb_f32", sum);
  }

  /**
   * Calls the C function for Core {@code cg_tm}; result in K.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double cgTm(double sum) {
    return Native.f64("rm_chemprops_cg_tm", sum);
  }

  /**
   * Calls the C function for Core {@code cg_tm}; result in K.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float cgTm(float sum) {
    return Native.f32("rm_chemprops_cg_tm_f32", sum);
  }

  /**
   * Calls the C function for Core {@code cg_omega}; result in dimensionless.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double cgOmega(double sum) {
    return Native.f64("rm_chemprops_cg_omega", sum);
  }

  /**
   * Calls the C function for Core {@code cg_omega}; result in dimensionless.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float cgOmega(float sum) {
    return Native.f32("rm_chemprops_cg_omega_f32", sum);
  }

  /**
   * Calls the C function for Core {@code rackett_volume}; result in m^3/mol.
   *
   * @param tc the input {@code tc}
   * @param pc the input {@code pc}
   * @param zra the input {@code zra}
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double rackettVolume(double tc, double pc, double zra, double t) {
    return Native.f64("rm_chemprops_rackett_volume", tc, pc, zra, t);
  }

  /**
   * Calls the C function for Core {@code rackett_volume}; result in m^3/mol.
   *
   * @param tc the input {@code tc}
   * @param pc the input {@code pc}
   * @param zra the input {@code zra}
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float rackettVolume(float tc, float pc, float zra, float t) {
    return Native.f32("rm_chemprops_rackett_volume_f32", tc, pc, zra, t);
  }

  /**
   * Calls the C function for Core {@code rackett_volume_ref}; result in m^3/mol.
   *
   * @param tc the input {@code tc}
   * @param zra the input {@code zra}
   * @param tRef the input {@code t_ref}
   * @param vRef the input {@code v_ref}
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double rackettVolumeRef(double tc, double zra, double tRef, double vRef, double t) {
    return Native.f64("rm_chemprops_rackett_volume_ref", tc, zra, tRef, vRef, t);
  }

  /**
   * Calls the C function for Core {@code rackett_volume_ref}; result in m^3/mol.
   *
   * @param tc the input {@code tc}
   * @param zra the input {@code zra}
   * @param tRef the input {@code t_ref}
   * @param vRef the input {@code v_ref}
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float rackettVolumeRef(float tc, float zra, float tRef, float vRef, float t) {
    return Native.f32("rm_chemprops_rackett_volume_ref_f32", tc, zra, tRef, vRef, t);
  }

  /**
   * Calls the C function for Core {@code costald_volume}; result in m^3/mol.
   *
   * @param tc the input {@code tc}
   * @param vStar the input {@code v_star}
   * @param omega the input {@code omega}
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double costaldVolume(double tc, double vStar, double omega, double t) {
    return Native.f64("rm_chemprops_costald_volume", tc, vStar, omega, t);
  }

  /**
   * Calls the C function for Core {@code costald_volume}; result in m^3/mol.
   *
   * @param tc the input {@code tc}
   * @param vStar the input {@code v_star}
   * @param omega the input {@code omega}
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float costaldVolume(float tc, float vStar, float omega, float t) {
    return Native.f32("rm_chemprops_costald_volume_f32", tc, vStar, omega, t);
  }

  /**
   * Calls the C function for Core {@code dippr_100}; result in caller coefficient units.
   *
   * @param c the input {@code c} (an array)
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static double dippr100(double[] c, double t) {
    require(c, 5, "c");
    return Native.f64("rm_chemprops_dippr_100", c, t);
  }

  /**
   * Calls the C function for Core {@code dippr_100}; result in caller coefficient units.
   *
   * @param c the input {@code c} (an array)
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static float dippr100(float[] c, float t) {
    require(c, 5, "c");
    return Native.f32("rm_chemprops_dippr_100_f32", c, t);
  }

  /**
   * Calls the C function for Core {@code dippr_101}; result in caller coefficient units.
   *
   * @param c the input {@code c} (an array)
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static double dippr101(double[] c, double t) {
    require(c, 5, "c");
    return Native.f64("rm_chemprops_dippr_101", c, t);
  }

  /**
   * Calls the C function for Core {@code dippr_101}; result in caller coefficient units.
   *
   * @param c the input {@code c} (an array)
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static float dippr101(float[] c, float t) {
    require(c, 5, "c");
    return Native.f32("rm_chemprops_dippr_101_f32", c, t);
  }

  /**
   * Calls the C function for Core {@code dippr_102}; result in caller coefficient units.
   *
   * @param c the input {@code c} (an array)
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static double dippr102(double[] c, double t) {
    require(c, 4, "c");
    return Native.f64("rm_chemprops_dippr_102", c, t);
  }

  /**
   * Calls the C function for Core {@code dippr_102}; result in caller coefficient units.
   *
   * @param c the input {@code c} (an array)
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static float dippr102(float[] c, float t) {
    require(c, 4, "c");
    return Native.f32("rm_chemprops_dippr_102_f32", c, t);
  }

  /**
   * Calls the C function for Core {@code dippr_104}; result in caller coefficient units.
   *
   * @param c the input {@code c} (an array)
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static double dippr104(double[] c, double t) {
    require(c, 5, "c");
    return Native.f64("rm_chemprops_dippr_104", c, t);
  }

  /**
   * Calls the C function for Core {@code dippr_104}; result in caller coefficient units.
   *
   * @param c the input {@code c} (an array)
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static float dippr104(float[] c, float t) {
    require(c, 5, "c");
    return Native.f32("rm_chemprops_dippr_104_f32", c, t);
  }

  /**
   * Calls the C function for Core {@code dippr_105}; result in caller coefficient units.
   *
   * @param c the input {@code c} (an array)
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static double dippr105(double[] c, double t) {
    require(c, 4, "c");
    return Native.f64("rm_chemprops_dippr_105", c, t);
  }

  /**
   * Calls the C function for Core {@code dippr_105}; result in caller coefficient units.
   *
   * @param c the input {@code c} (an array)
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static float dippr105(float[] c, float t) {
    require(c, 4, "c");
    return Native.f32("rm_chemprops_dippr_105_f32", c, t);
  }

  /**
   * Calls the C function for Core {@code dippr_106}; result in caller coefficient units.
   *
   * @param c the input {@code c} (an array)
   * @param tc the input {@code tc}
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static double dippr106(double[] c, double tc, double t) {
    require(c, 5, "c");
    return Native.f64("rm_chemprops_dippr_106", c, tc, t);
  }

  /**
   * Calls the C function for Core {@code dippr_106}; result in caller coefficient units.
   *
   * @param c the input {@code c} (an array)
   * @param tc the input {@code tc}
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static float dippr106(float[] c, float tc, float t) {
    require(c, 5, "c");
    return Native.f32("rm_chemprops_dippr_106_f32", c, tc, t);
  }

  /**
   * Calls the C function for Core {@code dippr_107}; result in caller coefficient units.
   *
   * @param c the input {@code c} (an array)
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static double dippr107(double[] c, double t) {
    require(c, 5, "c");
    return Native.f64("rm_chemprops_dippr_107", c, t);
  }

  /**
   * Calls the C function for Core {@code dippr_107}; result in caller coefficient units.
   *
   * @param c the input {@code c} (an array)
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static float dippr107(float[] c, float t) {
    require(c, 5, "c");
    return Native.f32("rm_chemprops_dippr_107_f32", c, t);
  }

  /**
   * Calls the C function for Core {@code joback_tb}; result in K.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double jobackTb(double sum) {
    return Native.f64("rm_chemprops_joback_tb", sum);
  }

  /**
   * Calls the C function for Core {@code joback_tb}; result in K.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float jobackTb(float sum) {
    return Native.f32("rm_chemprops_joback_tb_f32", sum);
  }

  /**
   * Calls the C function for Core {@code joback_tm}; result in K.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double jobackTm(double sum) {
    return Native.f64("rm_chemprops_joback_tm", sum);
  }

  /**
   * Calls the C function for Core {@code joback_tm}; result in K.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float jobackTm(float sum) {
    return Native.f32("rm_chemprops_joback_tm_f32", sum);
  }

  /**
   * Calls the C function for Core {@code joback_tc}; result in K.
   *
   * @param tb the input {@code tb}
   * @param sum the input {@code sum}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double jobackTc(double tb, double sum) {
    return Native.f64("rm_chemprops_joback_tc", tb, sum);
  }

  /**
   * Calls the C function for Core {@code joback_tc}; result in K.
   *
   * @param tb the input {@code tb}
   * @param sum the input {@code sum}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float jobackTc(float tb, float sum) {
    return Native.f32("rm_chemprops_joback_tc_f32", tb, sum);
  }

  /**
   * Calls the C function for Core {@code joback_pc}; result in Pa.
   *
   * @param atoms the input {@code atoms}
   * @param sum the input {@code sum}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double jobackPc(double atoms, double sum) {
    return Native.f64("rm_chemprops_joback_pc", atoms, sum);
  }

  /**
   * Calls the C function for Core {@code joback_pc}; result in Pa.
   *
   * @param atoms the input {@code atoms}
   * @param sum the input {@code sum}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float jobackPc(float atoms, float sum) {
    return Native.f32("rm_chemprops_joback_pc_f32", atoms, sum);
  }

  /**
   * Calls the C function for Core {@code joback_vc}; result in m^3/mol.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double jobackVc(double sum) {
    return Native.f64("rm_chemprops_joback_vc", sum);
  }

  /**
   * Calls the C function for Core {@code joback_vc}; result in m^3/mol.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float jobackVc(float sum) {
    return Native.f32("rm_chemprops_joback_vc_f32", sum);
  }

  /**
   * Calls the C function for Core {@code joback_hf}; result in J/mol.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double jobackHf(double sum) {
    return Native.f64("rm_chemprops_joback_hf", sum);
  }

  /**
   * Calls the C function for Core {@code joback_hf}; result in J/mol.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float jobackHf(float sum) {
    return Native.f32("rm_chemprops_joback_hf_f32", sum);
  }

  /**
   * Calls the C function for Core {@code joback_gf}; result in J/mol.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double jobackGf(double sum) {
    return Native.f64("rm_chemprops_joback_gf", sum);
  }

  /**
   * Calls the C function for Core {@code joback_gf}; result in J/mol.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float jobackGf(float sum) {
    return Native.f32("rm_chemprops_joback_gf_f32", sum);
  }

  /**
   * Calls the C function for Core {@code joback_hvap}; result in J/mol.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double jobackHvap(double sum) {
    return Native.f64("rm_chemprops_joback_hvap", sum);
  }

  /**
   * Calls the C function for Core {@code joback_hvap}; result in J/mol.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float jobackHvap(float sum) {
    return Native.f32("rm_chemprops_joback_hvap_f32", sum);
  }

  /**
   * Calls the C function for Core {@code joback_hfus}; result in J/mol.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double jobackHfus(double sum) {
    return Native.f64("rm_chemprops_joback_hfus", sum);
  }

  /**
   * Calls the C function for Core {@code joback_hfus}; result in J/mol.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float jobackHfus(float sum) {
    return Native.f32("rm_chemprops_joback_hfus_f32", sum);
  }

  /**
   * Calls the C function for Core {@code joback_cp}; result in J/(mol K).
   *
   * @param sums the input {@code sums} (an array)
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static double jobackCp(double[] sums, double t) {
    require(sums, 4, "sums");
    return Native.f64("rm_chemprops_joback_cp", sums, t);
  }

  /**
   * Calls the C function for Core {@code joback_cp}; result in J/(mol K).
   *
   * @param sums the input {@code sums} (an array)
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static float jobackCp(float[] sums, float t) {
    require(sums, 4, "sums");
    return Native.f32("rm_chemprops_joback_cp_f32", sums, t);
  }

  /**
   * Calls the C function for Core {@code joback_viscosity}; result in Pa s.
   *
   * @param mw the input {@code mw}
   * @param sums the input {@code sums} (an array)
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static double jobackViscosity(double mw, double[] sums, double t) {
    require(sums, 2, "sums");
    return Native.f64("rm_chemprops_joback_viscosity", mw, sums, t);
  }

  /**
   * Calls the C function for Core {@code joback_viscosity}; result in Pa s.
   *
   * @param mw the input {@code mw}
   * @param sums the input {@code sums} (an array)
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static float jobackViscosity(float mw, float[] sums, float t) {
    require(sums, 2, "sums");
    return Native.f32("rm_chemprops_joback_viscosity_f32", mw, sums, t);
  }

  /**
   * Calls the C function for Core {@code lydersen_tc}; result in K.
   *
   * @param tb the input {@code tb}
   * @param sum the input {@code sum}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double lydersenTc(double tb, double sum) {
    return Native.f64("rm_chemprops_lydersen_tc", tb, sum);
  }

  /**
   * Calls the C function for Core {@code lydersen_tc}; result in K.
   *
   * @param tb the input {@code tb}
   * @param sum the input {@code sum}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float lydersenTc(float tb, float sum) {
    return Native.f32("rm_chemprops_lydersen_tc_f32", tb, sum);
  }

  /**
   * Calls the C function for Core {@code lydersen_pc}; result in Pa.
   *
   * @param mw the input {@code mw}
   * @param sum the input {@code sum}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double lydersenPc(double mw, double sum) {
    return Native.f64("rm_chemprops_lydersen_pc", mw, sum);
  }

  /**
   * Calls the C function for Core {@code lydersen_pc}; result in Pa.
   *
   * @param mw the input {@code mw}
   * @param sum the input {@code sum}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float lydersenPc(float mw, float sum) {
    return Native.f32("rm_chemprops_lydersen_pc_f32", mw, sum);
  }

  /**
   * Calls the C function for Core {@code lydersen_vc}; result in m^3/mol.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double lydersenVc(double sum) {
    return Native.f64("rm_chemprops_lydersen_vc", sum);
  }

  /**
   * Calls the C function for Core {@code lydersen_vc}; result in m^3/mol.
   *
   * @param sum the input {@code sum}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float lydersenVc(float sum) {
    return Native.f32("rm_chemprops_lydersen_vc_f32", sum);
  }

  /**
   * Calls the C function for Core {@code nasa7_cp_r}; result dimensionless.
   *
   * @param a the input {@code a} (an array)
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static double nasa7CpR(double[] a, double t) {
    require(a, 7, "a");
    return Native.f64("rm_chemprops_nasa7_cp_r", a, t);
  }

  /**
   * Calls the C function for Core {@code nasa7_cp_r}; result dimensionless.
   *
   * @param a the input {@code a} (an array)
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static float nasa7CpR(float[] a, float t) {
    require(a, 7, "a");
    return Native.f32("rm_chemprops_nasa7_cp_r_f32", a, t);
  }

  /**
   * Calls the C function for Core {@code nasa7_h_rt}; result dimensionless.
   *
   * @param a the input {@code a} (an array)
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static double nasa7HRt(double[] a, double t) {
    require(a, 7, "a");
    return Native.f64("rm_chemprops_nasa7_h_rt", a, t);
  }

  /**
   * Calls the C function for Core {@code nasa7_h_rt}; result dimensionless.
   *
   * @param a the input {@code a} (an array)
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static float nasa7HRt(float[] a, float t) {
    require(a, 7, "a");
    return Native.f32("rm_chemprops_nasa7_h_rt_f32", a, t);
  }

  /**
   * Calls the C function for Core {@code nasa7_s_r}; result dimensionless.
   *
   * @param a the input {@code a} (an array)
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static double nasa7SR(double[] a, double t) {
    require(a, 7, "a");
    return Native.f64("rm_chemprops_nasa7_s_r", a, t);
  }

  /**
   * Calls the C function for Core {@code nasa7_s_r}; result dimensionless.
   *
   * @param a the input {@code a} (an array)
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static float nasa7SR(float[] a, float t) {
    require(a, 7, "a");
    return Native.f32("rm_chemprops_nasa7_s_r_f32", a, t);
  }

  /**
   * Calls the C function for Core {@code nasa9_cp_r}; result dimensionless.
   *
   * @param a the input {@code a} (an array)
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static double nasa9CpR(double[] a, double t) {
    require(a, 9, "a");
    return Native.f64("rm_chemprops_nasa9_cp_r", a, t);
  }

  /**
   * Calls the C function for Core {@code nasa9_cp_r}; result dimensionless.
   *
   * @param a the input {@code a} (an array)
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static float nasa9CpR(float[] a, float t) {
    require(a, 9, "a");
    return Native.f32("rm_chemprops_nasa9_cp_r_f32", a, t);
  }

  /**
   * Calls the C function for Core {@code nasa9_h_rt}; result dimensionless.
   *
   * @param a the input {@code a} (an array)
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static double nasa9HRt(double[] a, double t) {
    require(a, 9, "a");
    return Native.f64("rm_chemprops_nasa9_h_rt", a, t);
  }

  /**
   * Calls the C function for Core {@code nasa9_h_rt}; result dimensionless.
   *
   * @param a the input {@code a} (an array)
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static float nasa9HRt(float[] a, float t) {
    require(a, 9, "a");
    return Native.f32("rm_chemprops_nasa9_h_rt_f32", a, t);
  }

  /**
   * Calls the C function for Core {@code nasa9_s_r}; result dimensionless.
   *
   * @param a the input {@code a} (an array)
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static double nasa9SR(double[] a, double t) {
    require(a, 9, "a");
    return Native.f64("rm_chemprops_nasa9_s_r", a, t);
  }

  /**
   * Calls the C function for Core {@code nasa9_s_r}; result dimensionless.
   *
   * @param a the input {@code a} (an array)
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static float nasa9SR(float[] a, float t) {
    require(a, 9, "a");
    return Native.f32("rm_chemprops_nasa9_s_r_f32", a, t);
  }

  /**
   * Calls the C function for Core {@code shomate_cp}; result in J/(mol K).
   *
   * @param c the input {@code c} (an array)
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static double shomateCp(double[] c, double t) {
    require(c, 8, "c");
    return Native.f64("rm_chemprops_shomate_cp", c, t);
  }

  /**
   * Calls the C function for Core {@code shomate_cp}; result in J/(mol K).
   *
   * @param c the input {@code c} (an array)
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static float shomateCp(float[] c, float t) {
    require(c, 8, "c");
    return Native.f32("rm_chemprops_shomate_cp_f32", c, t);
  }

  /**
   * Calls the C function for Core {@code shomate_enthalpy}; result in kJ/mol.
   *
   * @param c the input {@code c} (an array)
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static double shomateEnthalpy(double[] c, double t) {
    require(c, 8, "c");
    return Native.f64("rm_chemprops_shomate_enthalpy", c, t);
  }

  /**
   * Calls the C function for Core {@code shomate_enthalpy}; result in kJ/mol.
   *
   * @param c the input {@code c} (an array)
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static float shomateEnthalpy(float[] c, float t) {
    require(c, 8, "c");
    return Native.f32("rm_chemprops_shomate_enthalpy_f32", c, t);
  }

  /**
   * Calls the C function for Core {@code shomate_entropy}; result in J/(mol K).
   *
   * @param c the input {@code c} (an array)
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static double shomateEntropy(double[] c, double t) {
    require(c, 8, "c");
    return Native.f64("rm_chemprops_shomate_entropy", c, t);
  }

  /**
   * Calls the C function for Core {@code shomate_entropy}; result in J/(mol K).
   *
   * @param c the input {@code c} (an array)
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static float shomateEntropy(float[] c, float t) {
    require(c, 8, "c");
    return Native.f32("rm_chemprops_shomate_entropy_f32", c, t);
  }

  /**
   * Calls the C function for Core {@code letsou_stiel_viscosity}; result in Pa s.
   *
   * @param tc the input {@code tc}
   * @param pc the input {@code pc}
   * @param omega the input {@code omega}
   * @param mw the input {@code mw}
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double letsouStielViscosity(double tc, double pc, double omega, double mw, double t) {
    return Native.f64("rm_chemprops_letsou_stiel_viscosity", tc, pc, omega, mw, t);
  }

  /**
   * Calls the C function for Core {@code letsou_stiel_viscosity}; result in Pa s.
   *
   * @param tc the input {@code tc}
   * @param pc the input {@code pc}
   * @param omega the input {@code omega}
   * @param mw the input {@code mw}
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float letsouStielViscosity(float tc, float pc, float omega, float mw, float t) {
    return Native.f32("rm_chemprops_letsou_stiel_viscosity_f32", tc, pc, omega, mw, t);
  }

  /**
   * Calls the C function for Core {@code chapman_enskog_viscosity}; result in Pa s.
   *
   * @param mw the input {@code mw}
   * @param sigma the input {@code sigma}
   * @param epsK the input {@code eps_k}
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double chapmanEnskogViscosity(double mw, double sigma, double epsK, double t) {
    return Native.f64("rm_chemprops_chapman_enskog_viscosity", mw, sigma, epsK, t);
  }

  /**
   * Calls the C function for Core {@code chapman_enskog_viscosity}; result in Pa s.
   *
   * @param mw the input {@code mw}
   * @param sigma the input {@code sigma}
   * @param epsK the input {@code eps_k}
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float chapmanEnskogViscosity(float mw, float sigma, float epsK, float t) {
    return Native.f32("rm_chemprops_chapman_enskog_viscosity_f32", mw, sigma, epsK, t);
  }

  /**
   * Calls the C function for Core {@code sato_riedel_conductivity}; result in W/(m K).
   *
   * @param tc the input {@code tc}
   * @param tb the input {@code tb}
   * @param mw the input {@code mw}
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double satoRiedelConductivity(double tc, double tb, double mw, double t) {
    return Native.f64("rm_chemprops_sato_riedel_conductivity", tc, tb, mw, t);
  }

  /**
   * Calls the C function for Core {@code sato_riedel_conductivity}; result in W/(m K).
   *
   * @param tc the input {@code tc}
   * @param tb the input {@code tb}
   * @param mw the input {@code mw}
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float satoRiedelConductivity(float tc, float tb, float mw, float t) {
    return Native.f32("rm_chemprops_sato_riedel_conductivity_f32", tc, tb, mw, t);
  }

  /**
   * Calls the C function for Core {@code eucken_conductivity}; result in W/(m K).
   *
   * @param mw the input {@code mw}
   * @param cv the input {@code cv}
   * @param eta the input {@code eta}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double euckenConductivity(double mw, double cv, double eta) {
    return Native.f64("rm_chemprops_eucken_conductivity", mw, cv, eta);
  }

  /**
   * Calls the C function for Core {@code eucken_conductivity}; result in W/(m K).
   *
   * @param mw the input {@code mw}
   * @param cv the input {@code cv}
   * @param eta the input {@code eta}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float euckenConductivity(float mw, float cv, float eta) {
    return Native.f32("rm_chemprops_eucken_conductivity_f32", mw, cv, eta);
  }

  /**
   * Calls the C function for Core {@code eucken_modified_conductivity}; result in W/(m K).
   *
   * @param mw the input {@code mw}
   * @param cv the input {@code cv}
   * @param eta the input {@code eta}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double euckenModifiedConductivity(double mw, double cv, double eta) {
    return Native.f64("rm_chemprops_eucken_modified_conductivity", mw, cv, eta);
  }

  /**
   * Calls the C function for Core {@code eucken_modified_conductivity}; result in W/(m K).
   *
   * @param mw the input {@code mw}
   * @param cv the input {@code cv}
   * @param eta the input {@code eta}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float euckenModifiedConductivity(float mw, float cv, float eta) {
    return Native.f32("rm_chemprops_eucken_modified_conductivity_f32", mw, cv, eta);
  }

  /**
   * Calls the C function for Core {@code antoine_pressure}; result in Pa.
   *
   * @param a the input {@code a}
   * @param b the input {@code b}
   * @param c the input {@code c}
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double antoinePressure(double a, double b, double c, double t) {
    return Native.f64("rm_chemprops_antoine_pressure", a, b, c, t);
  }

  /**
   * Calls the C function for Core {@code antoine_pressure}; result in Pa.
   *
   * @param a the input {@code a}
   * @param b the input {@code b}
   * @param c the input {@code c}
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float antoinePressure(float a, float b, float c, float t) {
    return Native.f32("rm_chemprops_antoine_pressure_f32", a, b, c, t);
  }

  /**
   * Calls the C function for Core {@code antoine_temperature}; result in K.
   *
   * @param a the input {@code a}
   * @param b the input {@code b}
   * @param c the input {@code c}
   * @param p the input {@code p}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double antoineTemperature(double a, double b, double c, double p) {
    return Native.f64("rm_chemprops_antoine_temperature", a, b, c, p);
  }

  /**
   * Calls the C function for Core {@code antoine_temperature}; result in K.
   *
   * @param a the input {@code a}
   * @param b the input {@code b}
   * @param c the input {@code c}
   * @param p the input {@code p}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float antoineTemperature(float a, float b, float c, float p) {
    return Native.f32("rm_chemprops_antoine_temperature_f32", a, b, c, p);
  }

  /**
   * Calls the C function for Core {@code wagner_pressure}; result in Pa.
   *
   * @param coef the input {@code coef} (an array)
   * @param tc the input {@code tc}
   * @param pc the input {@code pc}
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static double wagnerPressure(double[] coef, double tc, double pc, double t) {
    require(coef, 4, "coef");
    return Native.f64("rm_chemprops_wagner_pressure", coef, tc, pc, t);
  }

  /**
   * Calls the C function for Core {@code wagner_pressure}; result in Pa.
   *
   * @param coef the input {@code coef} (an array)
   * @param tc the input {@code tc}
   * @param pc the input {@code pc}
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static float wagnerPressure(float[] coef, float tc, float pc, float t) {
    require(coef, 4, "coef");
    return Native.f32("rm_chemprops_wagner_pressure_f32", coef, tc, pc, t);
  }

  /**
   * Calls the C function for Core {@code wagner36_pressure}; result in Pa.
   *
   * @param coef the input {@code coef} (an array)
   * @param tc the input {@code tc}
   * @param pc the input {@code pc}
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static double wagner36Pressure(double[] coef, double tc, double pc, double t) {
    require(coef, 4, "coef");
    return Native.f64("rm_chemprops_wagner36_pressure", coef, tc, pc, t);
  }

  /**
   * Calls the C function for Core {@code wagner36_pressure}; result in Pa.
   *
   * @param coef the input {@code coef} (an array)
   * @param tc the input {@code tc}
   * @param pc the input {@code pc}
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static float wagner36Pressure(float[] coef, float tc, float pc, float t) {
    require(coef, 4, "coef");
    return Native.f32("rm_chemprops_wagner36_pressure_f32", coef, tc, pc, t);
  }

  /**
   * Calls the C function for Core {@code lee_kesler_pressure}; result in Pa.
   *
   * @param tc the input {@code tc}
   * @param pc the input {@code pc}
   * @param omega the input {@code omega}
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double leeKeslerPressure(double tc, double pc, double omega, double t) {
    return Native.f64("rm_chemprops_lee_kesler_pressure", tc, pc, omega, t);
  }

  /**
   * Calls the C function for Core {@code lee_kesler_pressure}; result in Pa.
   *
   * @param tc the input {@code tc}
   * @param pc the input {@code pc}
   * @param omega the input {@code omega}
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float leeKeslerPressure(float tc, float pc, float omega, float t) {
    return Native.f32("rm_chemprops_lee_kesler_pressure_f32", tc, pc, omega, t);
  }

  /**
   * Calls the C function for Core {@code ambrose_walton_pressure}; result in Pa.
   *
   * @param tc the input {@code tc}
   * @param pc the input {@code pc}
   * @param omega the input {@code omega}
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double ambroseWaltonPressure(double tc, double pc, double omega, double t) {
    return Native.f64("rm_chemprops_ambrose_walton_pressure", tc, pc, omega, t);
  }

  /**
   * Calls the C function for Core {@code ambrose_walton_pressure}; result in Pa.
   *
   * @param tc the input {@code tc}
   * @param pc the input {@code pc}
   * @param omega the input {@code omega}
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float ambroseWaltonPressure(float tc, float pc, float omega, float t) {
    return Native.f32("rm_chemprops_ambrose_walton_pressure_f32", tc, pc, omega, t);
  }

  /**
   * Calls the C function for Core {@code acentric_factor}; result dimensionless.
   *
   * @param pc the input {@code pc}
   * @param psat the input {@code psat}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double acentricFactor(double pc, double psat) {
    return Native.f64("rm_chemprops_acentric_factor", pc, psat);
  }

  /**
   * Calls the C function for Core {@code acentric_factor}; result dimensionless.
   *
   * @param pc the input {@code pc}
   * @param psat the input {@code psat}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float acentricFactor(float pc, float psat) {
    return Native.f32("rm_chemprops_acentric_factor_f32", pc, psat);
  }

  /**
   * Calls the C function for Core {@code lee_kesler_acentric}; result dimensionless.
   *
   * @param tc the input {@code tc}
   * @param pc the input {@code pc}
   * @param tb the input {@code tb}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double leeKeslerAcentric(double tc, double pc, double tb) {
    return Native.f64("rm_chemprops_lee_kesler_acentric", tc, pc, tb);
  }

  /**
   * Calls the C function for Core {@code lee_kesler_acentric}; result dimensionless.
   *
   * @param tc the input {@code tc}
   * @param pc the input {@code pc}
   * @param tb the input {@code tb}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float leeKeslerAcentric(float tc, float pc, float tb) {
    return Native.f32("rm_chemprops_lee_kesler_acentric_f32", tc, pc, tb);
  }

  /**
   * Calls the C function for Core {@code watson_enthalpy}; result in the unit of {@code h_ref}.
   *
   * @param tc the input {@code tc}
   * @param tRef the input {@code t_ref}
   * @param hRef the input {@code h_ref}
   * @param n the input {@code n}
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double watsonEnthalpy(double tc, double tRef, double hRef, double n, double t) {
    return Native.f64("rm_chemprops_watson_enthalpy", tc, tRef, hRef, n, t);
  }

  /**
   * Calls the C function for Core {@code watson_enthalpy}; result in the unit of {@code h_ref}.
   *
   * @param tc the input {@code tc}
   * @param tRef the input {@code t_ref}
   * @param hRef the input {@code h_ref}
   * @param n the input {@code n}
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float watsonEnthalpy(float tc, float tRef, float hRef, float n, float t) {
    return Native.f32("rm_chemprops_watson_enthalpy_f32", tc, tRef, hRef, n, t);
  }

  /**
   * Calls the C function for Core {@code pitzer_enthalpy}; result in J/mol.
   *
   * @param tc the input {@code tc}
   * @param omega the input {@code omega}
   * @param t the input {@code t}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double pitzerEnthalpy(double tc, double omega, double t) {
    return Native.f64("rm_chemprops_pitzer_enthalpy", tc, omega, t);
  }

  /**
   * Calls the C function for Core {@code pitzer_enthalpy}; result in J/mol.
   *
   * @param tc the input {@code tc}
   * @param omega the input {@code omega}
   * @param t the input {@code t}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float pitzerEnthalpy(float tc, float omega, float t) {
    return Native.f32("rm_chemprops_pitzer_enthalpy_f32", tc, omega, t);
  }

  /**
   * Calls the C function for Core {@code riedel_enthalpy}; result in J/mol.
   *
   * @param tc the input {@code tc}
   * @param pc the input {@code pc}
   * @param tb the input {@code tb}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double riedelEnthalpy(double tc, double pc, double tb) {
    return Native.f64("rm_chemprops_riedel_enthalpy", tc, pc, tb);
  }

  /**
   * Calls the C function for Core {@code riedel_enthalpy}; result in J/mol.
   *
   * @param tc the input {@code tc}
   * @param pc the input {@code pc}
   * @param tb the input {@code tb}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float riedelEnthalpy(float tc, float pc, float tb) {
    return Native.f32("rm_chemprops_riedel_enthalpy_f32", tc, pc, tb);
  }

  /**
   * Calls the C function for Core {@code chen_enthalpy}; result in J/mol.
   *
   * @param tc the input {@code tc}
   * @param pc the input {@code pc}
   * @param tb the input {@code tb}
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static double chenEnthalpy(double tc, double pc, double tb) {
    return Native.f64("rm_chemprops_chen_enthalpy", tc, pc, tb);
  }

  /**
   * Calls the C function for Core {@code chen_enthalpy}; result in J/mol.
   *
   * @param tc the input {@code tc}
   * @param pc the input {@code pc}
   * @param tb the input {@code tb}
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   */
  public static float chenEnthalpy(float tc, float pc, float tb) {
    return Native.f32("rm_chemprops_chen_enthalpy_f32", tc, pc, tb);
  }

  /**
   * Calls the C function for Core {@code group_sum}; result in caller contribution units.
   *
   * @param counts the input {@code counts} (an array)
   * @param values the input {@code values} (an array)
   * @return the result as {@code double}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static double groupSum(double[] counts, double[] values) {
    Objects.requireNonNull(counts, "counts");
    Objects.requireNonNull(values, "values");
    return Native.f64("rm_chemprops_group_sum", counts, (long) counts.length, values, (long) values.length);
  }

  /**
   * Calls the C function for Core {@code group_sum}; result in caller contribution units.
   *
   * @param counts the input {@code counts} (an array)
   * @param values the input {@code values} (an array)
   * @return the result as {@code float}
   * @throws ChempropsException when the C library rejects an input or has no value
   * @throws IllegalArgumentException when an array has the wrong length
   */
  public static float groupSum(float[] counts, float[] values) {
    Objects.requireNonNull(counts, "counts");
    Objects.requireNonNull(values, "values");
    return Native.f32("rm_chemprops_group_sum_f32", counts, (long) counts.length, values, (long) values.length);
  }

  /**
   * Calls {@code wagner_temperature}; result in K.
   * @param coef the coef input array
   * @param tc the tc input
   * @param pc the pc input
   * @param p the p input
   * @param tLo the t_lo input
   * @param tHi the t_hi input
   * @return the double result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static double wagnerTemperature(double[] coef, double tc, double pc, double p, double tLo, double tHi) {
    require(coef, 4, "coef");
    return Native.f64("rm_chemprops_wagner_temperature", coef, tc, pc, p, tLo, tHi);
  }

  /**
   * Calls {@code wagner_temperature}; result in K.
   * @param coef the coef input array
   * @param tc the tc input
   * @param pc the pc input
   * @param p the p input
   * @param tLo the t_lo input
   * @param tHi the t_hi input
   * @return the float result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static float wagnerTemperature(float[] coef, float tc, float pc, float p, float tLo, float tHi) {
    require(coef, 4, "coef");
    return Native.f32("rm_chemprops_wagner_temperature_f32", coef, tc, pc, p, tLo, tHi);
  }

  /**
   * Calls {@code wagner36_temperature}; result in K.
   * @param coef the coef input array
   * @param tc the tc input
   * @param pc the pc input
   * @param p the p input
   * @param tLo the t_lo input
   * @param tHi the t_hi input
   * @return the double result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static double wagner36Temperature(double[] coef, double tc, double pc, double p, double tLo, double tHi) {
    require(coef, 4, "coef");
    return Native.f64("rm_chemprops_wagner36_temperature", coef, tc, pc, p, tLo, tHi);
  }

  /**
   * Calls {@code wagner36_temperature}; result in K.
   * @param coef the coef input array
   * @param tc the tc input
   * @param pc the pc input
   * @param p the p input
   * @param tLo the t_lo input
   * @param tHi the t_hi input
   * @return the float result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static float wagner36Temperature(float[] coef, float tc, float pc, float p, float tLo, float tHi) {
    require(coef, 4, "coef");
    return Native.f32("rm_chemprops_wagner36_temperature_f32", coef, tc, pc, p, tLo, tHi);
  }

  /**
   * Calls {@code dippr_100_temperature}; result in K.
   * @param c the c input array
   * @param y the y input
   * @param tLo the t_lo input
   * @param tHi the t_hi input
   * @return the double result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static double dippr100Temperature(double[] c, double y, double tLo, double tHi) {
    require(c, 5, "c");
    return Native.f64("rm_chemprops_dippr_100_temperature", c, y, tLo, tHi);
  }

  /**
   * Calls {@code dippr_100_temperature}; result in K.
   * @param c the c input array
   * @param y the y input
   * @param tLo the t_lo input
   * @param tHi the t_hi input
   * @return the float result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static float dippr100Temperature(float[] c, float y, float tLo, float tHi) {
    require(c, 5, "c");
    return Native.f32("rm_chemprops_dippr_100_temperature_f32", c, y, tLo, tHi);
  }

  /**
   * Calls {@code dippr_101_temperature}; result in K.
   * @param c the c input array
   * @param y the y input
   * @param tLo the t_lo input
   * @param tHi the t_hi input
   * @return the double result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static double dippr101Temperature(double[] c, double y, double tLo, double tHi) {
    require(c, 5, "c");
    return Native.f64("rm_chemprops_dippr_101_temperature", c, y, tLo, tHi);
  }

  /**
   * Calls {@code dippr_101_temperature}; result in K.
   * @param c the c input array
   * @param y the y input
   * @param tLo the t_lo input
   * @param tHi the t_hi input
   * @return the float result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static float dippr101Temperature(float[] c, float y, float tLo, float tHi) {
    require(c, 5, "c");
    return Native.f32("rm_chemprops_dippr_101_temperature_f32", c, y, tLo, tHi);
  }

  /**
   * Calls {@code dippr_102_temperature}; result in K.
   * @param c the c input array
   * @param y the y input
   * @param tLo the t_lo input
   * @param tHi the t_hi input
   * @return the double result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static double dippr102Temperature(double[] c, double y, double tLo, double tHi) {
    require(c, 4, "c");
    return Native.f64("rm_chemprops_dippr_102_temperature", c, y, tLo, tHi);
  }

  /**
   * Calls {@code dippr_102_temperature}; result in K.
   * @param c the c input array
   * @param y the y input
   * @param tLo the t_lo input
   * @param tHi the t_hi input
   * @return the float result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static float dippr102Temperature(float[] c, float y, float tLo, float tHi) {
    require(c, 4, "c");
    return Native.f32("rm_chemprops_dippr_102_temperature_f32", c, y, tLo, tHi);
  }

  /**
   * Calls {@code dippr_104_temperature}; result in K.
   * @param c the c input array
   * @param y the y input
   * @param tLo the t_lo input
   * @param tHi the t_hi input
   * @return the double result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static double dippr104Temperature(double[] c, double y, double tLo, double tHi) {
    require(c, 5, "c");
    return Native.f64("rm_chemprops_dippr_104_temperature", c, y, tLo, tHi);
  }

  /**
   * Calls {@code dippr_104_temperature}; result in K.
   * @param c the c input array
   * @param y the y input
   * @param tLo the t_lo input
   * @param tHi the t_hi input
   * @return the float result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static float dippr104Temperature(float[] c, float y, float tLo, float tHi) {
    require(c, 5, "c");
    return Native.f32("rm_chemprops_dippr_104_temperature_f32", c, y, tLo, tHi);
  }

  /**
   * Calls {@code dippr_105_temperature}; result in K.
   * @param c the c input array
   * @param y the y input
   * @param tLo the t_lo input
   * @param tHi the t_hi input
   * @return the double result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static double dippr105Temperature(double[] c, double y, double tLo, double tHi) {
    require(c, 4, "c");
    return Native.f64("rm_chemprops_dippr_105_temperature", c, y, tLo, tHi);
  }

  /**
   * Calls {@code dippr_105_temperature}; result in K.
   * @param c the c input array
   * @param y the y input
   * @param tLo the t_lo input
   * @param tHi the t_hi input
   * @return the float result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static float dippr105Temperature(float[] c, float y, float tLo, float tHi) {
    require(c, 4, "c");
    return Native.f32("rm_chemprops_dippr_105_temperature_f32", c, y, tLo, tHi);
  }

  /**
   * Calls {@code dippr_106_temperature}; result in K.
   * @param c the c input array
   * @param tc the tc input
   * @param y the y input
   * @param tLo the t_lo input
   * @param tHi the t_hi input
   * @return the double result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static double dippr106Temperature(double[] c, double tc, double y, double tLo, double tHi) {
    require(c, 5, "c");
    return Native.f64("rm_chemprops_dippr_106_temperature", c, tc, y, tLo, tHi);
  }

  /**
   * Calls {@code dippr_106_temperature}; result in K.
   * @param c the c input array
   * @param tc the tc input
   * @param y the y input
   * @param tLo the t_lo input
   * @param tHi the t_hi input
   * @return the float result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static float dippr106Temperature(float[] c, float tc, float y, float tLo, float tHi) {
    require(c, 5, "c");
    return Native.f32("rm_chemprops_dippr_106_temperature_f32", c, tc, y, tLo, tHi);
  }

  /**
   * Calls {@code dippr_107_temperature}; result in K.
   * @param c the c input array
   * @param y the y input
   * @param tLo the t_lo input
   * @param tHi the t_hi input
   * @return the double result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static double dippr107Temperature(double[] c, double y, double tLo, double tHi) {
    require(c, 5, "c");
    return Native.f64("rm_chemprops_dippr_107_temperature", c, y, tLo, tHi);
  }

  /**
   * Calls {@code dippr_107_temperature}; result in K.
   * @param c the c input array
   * @param y the y input
   * @param tLo the t_lo input
   * @param tHi the t_hi input
   * @return the float result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static float dippr107Temperature(float[] c, float y, float tLo, float tHi) {
    require(c, 5, "c");
    return Native.f32("rm_chemprops_dippr_107_temperature_f32", c, y, tLo, tHi);
  }

  /**
   * Calls {@code kay_tc}; result in K.
   * @param x the x input array
   * @param tc the tc input array
   * @return the double result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static double kayTc(double[] x, double[] tc) {
    Objects.requireNonNull(x, "x");
    Objects.requireNonNull(tc, "tc");
    return Native.f64("rm_chemprops_kay_tc", x, (long) x.length, tc, (long) tc.length);
  }

  /**
   * Calls {@code kay_tc}; result in K.
   * @param x the x input array
   * @param tc the tc input array
   * @return the float result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static float kayTc(float[] x, float[] tc) {
    Objects.requireNonNull(x, "x");
    Objects.requireNonNull(tc, "tc");
    return Native.f32("rm_chemprops_kay_tc_f32", x, (long) x.length, tc, (long) tc.length);
  }

  /**
   * Calls {@code kay_pc}; result in caller input units.
   * @param x the x input array
   * @param pc the pc input array
   * @return the double result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static double kayPc(double[] x, double[] pc) {
    Objects.requireNonNull(x, "x");
    Objects.requireNonNull(pc, "pc");
    return Native.f64("rm_chemprops_kay_pc", x, (long) x.length, pc, (long) pc.length);
  }

  /**
   * Calls {@code kay_pc}; result in caller input units.
   * @param x the x input array
   * @param pc the pc input array
   * @return the float result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static float kayPc(float[] x, float[] pc) {
    Objects.requireNonNull(x, "x");
    Objects.requireNonNull(pc, "pc");
    return Native.f32("rm_chemprops_kay_pc_f32", x, (long) x.length, pc, (long) pc.length);
  }

  /**
   * Calls {@code kay_omega}; result in caller input units.
   * @param x the x input array
   * @param omega the omega input array
   * @return the double result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static double kayOmega(double[] x, double[] omega) {
    Objects.requireNonNull(x, "x");
    Objects.requireNonNull(omega, "omega");
    return Native.f64("rm_chemprops_kay_omega", x, (long) x.length, omega, (long) omega.length);
  }

  /**
   * Calls {@code kay_omega}; result in caller input units.
   * @param x the x input array
   * @param omega the omega input array
   * @return the float result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static float kayOmega(float[] x, float[] omega) {
    Objects.requireNonNull(x, "x");
    Objects.requireNonNull(omega, "omega");
    return Native.f32("rm_chemprops_kay_omega_f32", x, (long) x.length, omega, (long) omega.length);
  }

  /**
   * Calls {@code lorentz_sigma}; result in caller input units.
   * @param sigmaI the sigma_i input
   * @param sigmaJ the sigma_j input
   * @return the double result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static double lorentzSigma(double sigmaI, double sigmaJ) {

    return Native.f64("rm_chemprops_lorentz_sigma", sigmaI, sigmaJ);
  }

  /**
   * Calls {@code lorentz_sigma}; result in caller input units.
   * @param sigmaI the sigma_i input
   * @param sigmaJ the sigma_j input
   * @return the float result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static float lorentzSigma(float sigmaI, float sigmaJ) {

    return Native.f32("rm_chemprops_lorentz_sigma_f32", sigmaI, sigmaJ);
  }

  /**
   * Calls {@code berthelot_epsilon}; result in caller input units.
   * @param epsI the eps_i input
   * @param epsJ the eps_j input
   * @param kIj the k_ij input
   * @return the double result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static double berthelotEpsilon(double epsI, double epsJ, double kIj) {

    return Native.f64("rm_chemprops_berthelot_epsilon", epsI, epsJ, kIj);
  }

  /**
   * Calls {@code berthelot_epsilon}; result in caller input units.
   * @param epsI the eps_i input
   * @param epsJ the eps_j input
   * @param kIj the k_ij input
   * @return the float result
   * @throws ChempropsException when an input is invalid or no value exists
   */
  public static float berthelotEpsilon(float epsI, float epsJ, float kIj) {

    return Native.f32("rm_chemprops_berthelot_epsilon_f32", epsI, epsJ, kIj);
  }

  private static final class VersionHolder {
    static final String TEXT = Native.versionText();
  }

  private static Propagated propagate(
      String function, String[] names, ChempropsRecord record, double[] x, double[] u, double[] r) {
    return Native.propagate(function, names, record, x, u, r);
  }

  /**
   * Propagates standard deviations through {@code cg_tc} with the C function {@code rm_chemprops_cg_tc_propagate}.
   *
   * @param x the 1 input values, in the order sum
   * @param u the 1 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated cgTcPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_cg_tc_propagate", new String[] {"sum"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code cg_pc} with the C function {@code rm_chemprops_cg_pc_propagate}.
   *
   * @param x the 1 input values, in the order sum
   * @param u the 1 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated cgPcPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_cg_pc_propagate", new String[] {"sum"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code cg_vc} with the C function {@code rm_chemprops_cg_vc_propagate}.
   *
   * @param x the 1 input values, in the order sum
   * @param u the 1 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated cgVcPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_cg_vc_propagate", new String[] {"sum"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code cg_tb} with the C function {@code rm_chemprops_cg_tb_propagate}.
   *
   * @param x the 1 input values, in the order sum
   * @param u the 1 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated cgTbPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_cg_tb_propagate", new String[] {"sum"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code cg_tm} with the C function {@code rm_chemprops_cg_tm_propagate}.
   *
   * @param x the 1 input values, in the order sum
   * @param u the 1 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated cgTmPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_cg_tm_propagate", new String[] {"sum"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code cg_omega} with the C function {@code rm_chemprops_cg_omega_propagate}.
   *
   * @param x the 1 input values, in the order sum
   * @param u the 1 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated cgOmegaPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_cg_omega_propagate", new String[] {"sum"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code rackett_volume} with the C function {@code rm_chemprops_rackett_volume_propagate}.
   *
   * @param x the 4 input values, in the order tc, pc, zra, t
   * @param u the 4 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated rackettVolumePropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_rackett_volume_propagate", new String[] {"tc", "pc", "zra", "t"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code rackett_volume_ref} with the C function {@code rm_chemprops_rackett_volume_ref_propagate}.
   *
   * @param x the 5 input values, in the order tc, zra, tRef, vRef, t
   * @param u the 5 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated rackettVolumeRefPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_rackett_volume_ref_propagate", new String[] {"tc", "zra", "t_ref", "v_ref", "t"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code costald_volume} with the C function {@code rm_chemprops_costald_volume_propagate}.
   *
   * @param x the 4 input values, in the order tc, vStar, omega, t
   * @param u the 4 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated costaldVolumePropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_costald_volume_propagate", new String[] {"tc", "v_star", "omega", "t"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code joback_tb} with the C function {@code rm_chemprops_joback_tb_propagate}.
   *
   * @param x the 1 input values, in the order sum
   * @param u the 1 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated jobackTbPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_joback_tb_propagate", new String[] {"sum"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code joback_tm} with the C function {@code rm_chemprops_joback_tm_propagate}.
   *
   * @param x the 1 input values, in the order sum
   * @param u the 1 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated jobackTmPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_joback_tm_propagate", new String[] {"sum"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code joback_tc} with the C function {@code rm_chemprops_joback_tc_propagate}.
   *
   * @param x the 2 input values, in the order tb, sum
   * @param u the 2 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated jobackTcPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_joback_tc_propagate", new String[] {"tb", "sum"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code joback_pc} with the C function {@code rm_chemprops_joback_pc_propagate}.
   *
   * @param x the 2 input values, in the order atoms, sum
   * @param u the 2 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated jobackPcPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_joback_pc_propagate", new String[] {"atoms", "sum"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code joback_vc} with the C function {@code rm_chemprops_joback_vc_propagate}.
   *
   * @param x the 1 input values, in the order sum
   * @param u the 1 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated jobackVcPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_joback_vc_propagate", new String[] {"sum"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code joback_hf} with the C function {@code rm_chemprops_joback_hf_propagate}.
   *
   * @param x the 1 input values, in the order sum
   * @param u the 1 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated jobackHfPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_joback_hf_propagate", new String[] {"sum"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code joback_gf} with the C function {@code rm_chemprops_joback_gf_propagate}.
   *
   * @param x the 1 input values, in the order sum
   * @param u the 1 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated jobackGfPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_joback_gf_propagate", new String[] {"sum"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code joback_hvap} with the C function {@code rm_chemprops_joback_hvap_propagate}.
   *
   * @param x the 1 input values, in the order sum
   * @param u the 1 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated jobackHvapPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_joback_hvap_propagate", new String[] {"sum"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code joback_hfus} with the C function {@code rm_chemprops_joback_hfus_propagate}.
   *
   * @param x the 1 input values, in the order sum
   * @param u the 1 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated jobackHfusPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_joback_hfus_propagate", new String[] {"sum"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code lydersen_tc} with the C function {@code rm_chemprops_lydersen_tc_propagate}.
   *
   * @param x the 2 input values, in the order tb, sum
   * @param u the 2 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated lydersenTcPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_lydersen_tc_propagate", new String[] {"tb", "sum"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code lydersen_pc} with the C function {@code rm_chemprops_lydersen_pc_propagate}.
   *
   * @param x the 2 input values, in the order mw, sum
   * @param u the 2 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated lydersenPcPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_lydersen_pc_propagate", new String[] {"mw", "sum"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code lydersen_vc} with the C function {@code rm_chemprops_lydersen_vc_propagate}.
   *
   * @param x the 1 input values, in the order sum
   * @param u the 1 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated lydersenVcPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_lydersen_vc_propagate", new String[] {"sum"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code letsou_stiel_viscosity} with the C function {@code rm_chemprops_letsou_stiel_viscosity_propagate}.
   *
   * @param x the 5 input values, in the order tc, pc, omega, mw, t
   * @param u the 5 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated letsouStielViscosityPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_letsou_stiel_viscosity_propagate", new String[] {"tc", "pc", "omega", "mw", "t"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code chapman_enskog_viscosity} with the C function {@code rm_chemprops_chapman_enskog_viscosity_propagate}.
   *
   * @param x the 4 input values, in the order mw, sigma, epsK, t
   * @param u the 4 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated chapmanEnskogViscosityPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_chapman_enskog_viscosity_propagate", new String[] {"mw", "sigma", "eps_k", "t"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code sato_riedel_conductivity} with the C function {@code rm_chemprops_sato_riedel_conductivity_propagate}.
   *
   * @param x the 4 input values, in the order tc, tb, mw, t
   * @param u the 4 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated satoRiedelConductivityPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_sato_riedel_conductivity_propagate", new String[] {"tc", "tb", "mw", "t"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code eucken_conductivity} with the C function {@code rm_chemprops_eucken_conductivity_propagate}.
   *
   * @param x the 3 input values, in the order mw, cv, eta
   * @param u the 3 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated euckenConductivityPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_eucken_conductivity_propagate", new String[] {"mw", "cv", "eta"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code eucken_modified_conductivity} with the C function {@code rm_chemprops_eucken_modified_conductivity_propagate}.
   *
   * @param x the 3 input values, in the order mw, cv, eta
   * @param u the 3 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated euckenModifiedConductivityPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_eucken_modified_conductivity_propagate", new String[] {"mw", "cv", "eta"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code antoine_pressure} with the C function {@code rm_chemprops_antoine_pressure_propagate}.
   *
   * @param x the 4 input values, in the order a, b, c, t
   * @param u the 4 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated antoinePressurePropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_antoine_pressure_propagate", new String[] {"a", "b", "c", "t"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code antoine_temperature} with the C function {@code rm_chemprops_antoine_temperature_propagate}.
   *
   * @param x the 4 input values, in the order a, b, c, p
   * @param u the 4 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated antoineTemperaturePropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_antoine_temperature_propagate", new String[] {"a", "b", "c", "p"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code lee_kesler_pressure} with the C function {@code rm_chemprops_lee_kesler_pressure_propagate}.
   *
   * @param x the 4 input values, in the order tc, pc, omega, t
   * @param u the 4 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated leeKeslerPressurePropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_lee_kesler_pressure_propagate", new String[] {"tc", "pc", "omega", "t"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code ambrose_walton_pressure} with the C function {@code rm_chemprops_ambrose_walton_pressure_propagate}.
   *
   * @param x the 4 input values, in the order tc, pc, omega, t
   * @param u the 4 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated ambroseWaltonPressurePropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_ambrose_walton_pressure_propagate", new String[] {"tc", "pc", "omega", "t"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code acentric_factor} with the C function {@code rm_chemprops_acentric_factor_propagate}.
   *
   * @param x the 2 input values, in the order pc, psat
   * @param u the 2 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated acentricFactorPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_acentric_factor_propagate", new String[] {"pc", "psat"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code lee_kesler_acentric} with the C function {@code rm_chemprops_lee_kesler_acentric_propagate}.
   *
   * @param x the 3 input values, in the order tc, pc, tb
   * @param u the 3 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated leeKeslerAcentricPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_lee_kesler_acentric_propagate", new String[] {"tc", "pc", "tb"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code watson_enthalpy} with the C function {@code rm_chemprops_watson_enthalpy_propagate}.
   *
   * @param x the 5 input values, in the order tc, tRef, hRef, n, t
   * @param u the 5 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated watsonEnthalpyPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_watson_enthalpy_propagate", new String[] {"tc", "t_ref", "h_ref", "n", "t"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code pitzer_enthalpy} with the C function {@code rm_chemprops_pitzer_enthalpy_propagate}.
   *
   * @param x the 3 input values, in the order tc, omega, t
   * @param u the 3 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated pitzerEnthalpyPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_pitzer_enthalpy_propagate", new String[] {"tc", "omega", "t"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code riedel_enthalpy} with the C function {@code rm_chemprops_riedel_enthalpy_propagate}.
   *
   * @param x the 3 input values, in the order tc, pc, tb
   * @param u the 3 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated riedelEnthalpyPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_riedel_enthalpy_propagate", new String[] {"tc", "pc", "tb"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code chen_enthalpy} with the C function {@code rm_chemprops_chen_enthalpy_propagate}.
   *
   * @param x the 3 input values, in the order tc, pc, tb
   * @param u the 3 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated chenEnthalpyPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_chen_enthalpy_propagate", new String[] {"tc", "pc", "tb"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code lorentz_sigma} with the C function {@code rm_chemprops_lorentz_sigma_propagate}.
   *
   * @param x the 2 input values, in the order sigmaI, sigmaJ
   * @param u the 2 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated lorentzSigmaPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_lorentz_sigma_propagate", new String[] {"sigma_i", "sigma_j"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code berthelot_epsilon} with the C function {@code rm_chemprops_berthelot_epsilon_propagate}.
   *
   * @param x the 3 input values, in the order epsI, epsJ, kIj
   * @param u the 3 standard deviations
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated berthelotEpsilonPropagate(double[] x, double[] u, double[] r) {
    return propagate("rm_chemprops_berthelot_epsilon_propagate", new String[] {"eps_i", "eps_j", "k_ij"}, null, x, u, r);
  }
  /**
   * Propagates standard deviations through {@code record_eval} with the C function {@code rm_chemprops_record_eval_propagate}.
   *
   * @param record a record from {@link #parseRecord(String)}
   * @param x the 1 input value t
   * @param u the 1 standard deviation
   * @param r the row-major correlation matrix, or {@code null} for independent inputs
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated recordEvalPropagate(
      ChempropsRecord record, double[] x, double[] u, double[] r) {
    return propagate(
        "rm_chemprops_record_eval_propagate",
        new String[] {"t"},
        Objects.requireNonNull(record, "record"),
        x,
        u,
        r);
  }
  // BEGIN generated Measured overloads (tools/gen_java_overloads.py)

  /**
   * Works out {@code cgTc} with standard deviations, for independent inputs.
   *
   * @param sum the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated cgTc(Measured sum) {
    return cgTcPropagate(new double[] {sum.value()}, new double[] {sum.stdDev()}, null);
  }

  /**
   * Works out {@code cgPc} with standard deviations, for independent inputs.
   *
   * @param sum the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated cgPc(Measured sum) {
    return cgPcPropagate(new double[] {sum.value()}, new double[] {sum.stdDev()}, null);
  }

  /**
   * Works out {@code cgVc} with standard deviations, for independent inputs.
   *
   * @param sum the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated cgVc(Measured sum) {
    return cgVcPropagate(new double[] {sum.value()}, new double[] {sum.stdDev()}, null);
  }

  /**
   * Works out {@code cgTb} with standard deviations, for independent inputs.
   *
   * @param sum the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated cgTb(Measured sum) {
    return cgTbPropagate(new double[] {sum.value()}, new double[] {sum.stdDev()}, null);
  }

  /**
   * Works out {@code cgTm} with standard deviations, for independent inputs.
   *
   * @param sum the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated cgTm(Measured sum) {
    return cgTmPropagate(new double[] {sum.value()}, new double[] {sum.stdDev()}, null);
  }

  /**
   * Works out {@code cgOmega} with standard deviations, for independent inputs.
   *
   * @param sum the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated cgOmega(Measured sum) {
    return cgOmegaPropagate(new double[] {sum.value()}, new double[] {sum.stdDev()}, null);
  }

  /**
   * Works out {@code rackettVolume} with standard deviations, for independent inputs.
   *
   * @param tc the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param pc the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param zra the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param t the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated rackettVolume(Measured tc, Measured pc, Measured zra, Measured t) {
    return rackettVolumePropagate(new double[] {tc.value(), pc.value(), zra.value(), t.value()}, new double[] {tc.stdDev(), pc.stdDev(), zra.stdDev(), t.stdDev()}, null);
  }

  /**
   * Works out {@code rackettVolumeRef} with standard deviations, for independent inputs.
   *
   * @param tc the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param zra the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param tRef the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param vRef the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param t the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated rackettVolumeRef(Measured tc, Measured zra, Measured tRef, Measured vRef, Measured t) {
    return rackettVolumeRefPropagate(new double[] {tc.value(), zra.value(), tRef.value(), vRef.value(), t.value()}, new double[] {tc.stdDev(), zra.stdDev(), tRef.stdDev(), vRef.stdDev(), t.stdDev()}, null);
  }

  /**
   * Works out {@code costaldVolume} with standard deviations, for independent inputs.
   *
   * @param tc the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param vStar the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param omega the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param t the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated costaldVolume(Measured tc, Measured vStar, Measured omega, Measured t) {
    return costaldVolumePropagate(new double[] {tc.value(), vStar.value(), omega.value(), t.value()}, new double[] {tc.stdDev(), vStar.stdDev(), omega.stdDev(), t.stdDev()}, null);
  }

  /**
   * Works out {@code jobackTb} with standard deviations, for independent inputs.
   *
   * @param sum the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated jobackTb(Measured sum) {
    return jobackTbPropagate(new double[] {sum.value()}, new double[] {sum.stdDev()}, null);
  }

  /**
   * Works out {@code jobackTm} with standard deviations, for independent inputs.
   *
   * @param sum the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated jobackTm(Measured sum) {
    return jobackTmPropagate(new double[] {sum.value()}, new double[] {sum.stdDev()}, null);
  }

  /**
   * Works out {@code jobackTc} with standard deviations, for independent inputs.
   *
   * @param tb the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param sum the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated jobackTc(Measured tb, Measured sum) {
    return jobackTcPropagate(new double[] {tb.value(), sum.value()}, new double[] {tb.stdDev(), sum.stdDev()}, null);
  }

  /**
   * Works out {@code jobackPc} with standard deviations, for independent inputs.
   *
   * @param atoms the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param sum the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated jobackPc(Measured atoms, Measured sum) {
    return jobackPcPropagate(new double[] {atoms.value(), sum.value()}, new double[] {atoms.stdDev(), sum.stdDev()}, null);
  }

  /**
   * Works out {@code jobackVc} with standard deviations, for independent inputs.
   *
   * @param sum the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated jobackVc(Measured sum) {
    return jobackVcPropagate(new double[] {sum.value()}, new double[] {sum.stdDev()}, null);
  }

  /**
   * Works out {@code jobackHf} with standard deviations, for independent inputs.
   *
   * @param sum the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated jobackHf(Measured sum) {
    return jobackHfPropagate(new double[] {sum.value()}, new double[] {sum.stdDev()}, null);
  }

  /**
   * Works out {@code jobackGf} with standard deviations, for independent inputs.
   *
   * @param sum the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated jobackGf(Measured sum) {
    return jobackGfPropagate(new double[] {sum.value()}, new double[] {sum.stdDev()}, null);
  }

  /**
   * Works out {@code jobackHvap} with standard deviations, for independent inputs.
   *
   * @param sum the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated jobackHvap(Measured sum) {
    return jobackHvapPropagate(new double[] {sum.value()}, new double[] {sum.stdDev()}, null);
  }

  /**
   * Works out {@code jobackHfus} with standard deviations, for independent inputs.
   *
   * @param sum the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated jobackHfus(Measured sum) {
    return jobackHfusPropagate(new double[] {sum.value()}, new double[] {sum.stdDev()}, null);
  }

  /**
   * Works out {@code lydersenTc} with standard deviations, for independent inputs.
   *
   * @param tb the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param sum the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated lydersenTc(Measured tb, Measured sum) {
    return lydersenTcPropagate(new double[] {tb.value(), sum.value()}, new double[] {tb.stdDev(), sum.stdDev()}, null);
  }

  /**
   * Works out {@code lydersenPc} with standard deviations, for independent inputs.
   *
   * @param mw the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param sum the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated lydersenPc(Measured mw, Measured sum) {
    return lydersenPcPropagate(new double[] {mw.value(), sum.value()}, new double[] {mw.stdDev(), sum.stdDev()}, null);
  }

  /**
   * Works out {@code lydersenVc} with standard deviations, for independent inputs.
   *
   * @param sum the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated lydersenVc(Measured sum) {
    return lydersenVcPropagate(new double[] {sum.value()}, new double[] {sum.stdDev()}, null);
  }

  /**
   * Works out {@code letsouStielViscosity} with standard deviations, for independent inputs.
   *
   * @param tc the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param pc the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param omega the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param mw the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param t the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated letsouStielViscosity(Measured tc, Measured pc, Measured omega, Measured mw, Measured t) {
    return letsouStielViscosityPropagate(new double[] {tc.value(), pc.value(), omega.value(), mw.value(), t.value()}, new double[] {tc.stdDev(), pc.stdDev(), omega.stdDev(), mw.stdDev(), t.stdDev()}, null);
  }

  /**
   * Works out {@code chapmanEnskogViscosity} with standard deviations, for independent inputs.
   *
   * @param mw the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param sigma the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param epsK the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param t the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated chapmanEnskogViscosity(Measured mw, Measured sigma, Measured epsK, Measured t) {
    return chapmanEnskogViscosityPropagate(new double[] {mw.value(), sigma.value(), epsK.value(), t.value()}, new double[] {mw.stdDev(), sigma.stdDev(), epsK.stdDev(), t.stdDev()}, null);
  }

  /**
   * Works out {@code satoRiedelConductivity} with standard deviations, for independent inputs.
   *
   * @param tc the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param tb the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param mw the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param t the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated satoRiedelConductivity(Measured tc, Measured tb, Measured mw, Measured t) {
    return satoRiedelConductivityPropagate(new double[] {tc.value(), tb.value(), mw.value(), t.value()}, new double[] {tc.stdDev(), tb.stdDev(), mw.stdDev(), t.stdDev()}, null);
  }

  /**
   * Works out {@code euckenConductivity} with standard deviations, for independent inputs.
   *
   * @param mw the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param cv the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param eta the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated euckenConductivity(Measured mw, Measured cv, Measured eta) {
    return euckenConductivityPropagate(new double[] {mw.value(), cv.value(), eta.value()}, new double[] {mw.stdDev(), cv.stdDev(), eta.stdDev()}, null);
  }

  /**
   * Works out {@code euckenModifiedConductivity} with standard deviations, for independent inputs.
   *
   * @param mw the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param cv the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param eta the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated euckenModifiedConductivity(Measured mw, Measured cv, Measured eta) {
    return euckenModifiedConductivityPropagate(new double[] {mw.value(), cv.value(), eta.value()}, new double[] {mw.stdDev(), cv.stdDev(), eta.stdDev()}, null);
  }

  /**
   * Works out {@code antoinePressure} with standard deviations, for independent inputs.
   *
   * @param a the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param b the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param c the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param t the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated antoinePressure(Measured a, Measured b, Measured c, Measured t) {
    return antoinePressurePropagate(new double[] {a.value(), b.value(), c.value(), t.value()}, new double[] {a.stdDev(), b.stdDev(), c.stdDev(), t.stdDev()}, null);
  }

  /**
   * Works out {@code antoineTemperature} with standard deviations, for independent inputs.
   *
   * @param a the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param b the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param c the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param p the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated antoineTemperature(Measured a, Measured b, Measured c, Measured p) {
    return antoineTemperaturePropagate(new double[] {a.value(), b.value(), c.value(), p.value()}, new double[] {a.stdDev(), b.stdDev(), c.stdDev(), p.stdDev()}, null);
  }

  /**
   * Works out {@code leeKeslerPressure} with standard deviations, for independent inputs.
   *
   * @param tc the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param pc the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param omega the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param t the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated leeKeslerPressure(Measured tc, Measured pc, Measured omega, Measured t) {
    return leeKeslerPressurePropagate(new double[] {tc.value(), pc.value(), omega.value(), t.value()}, new double[] {tc.stdDev(), pc.stdDev(), omega.stdDev(), t.stdDev()}, null);
  }

  /**
   * Works out {@code ambroseWaltonPressure} with standard deviations, for independent inputs.
   *
   * @param tc the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param pc the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param omega the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param t the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated ambroseWaltonPressure(Measured tc, Measured pc, Measured omega, Measured t) {
    return ambroseWaltonPressurePropagate(new double[] {tc.value(), pc.value(), omega.value(), t.value()}, new double[] {tc.stdDev(), pc.stdDev(), omega.stdDev(), t.stdDev()}, null);
  }

  /**
   * Works out {@code acentricFactor} with standard deviations, for independent inputs.
   *
   * @param pc the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param psat the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated acentricFactor(Measured pc, Measured psat) {
    return acentricFactorPropagate(new double[] {pc.value(), psat.value()}, new double[] {pc.stdDev(), psat.stdDev()}, null);
  }

  /**
   * Works out {@code leeKeslerAcentric} with standard deviations, for independent inputs.
   *
   * @param tc the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param pc the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param tb the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated leeKeslerAcentric(Measured tc, Measured pc, Measured tb) {
    return leeKeslerAcentricPropagate(new double[] {tc.value(), pc.value(), tb.value()}, new double[] {tc.stdDev(), pc.stdDev(), tb.stdDev()}, null);
  }

  /**
   * Works out {@code watsonEnthalpy} with standard deviations, for independent inputs.
   *
   * @param tc the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param tRef the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param hRef the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param n the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param t the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated watsonEnthalpy(Measured tc, Measured tRef, Measured hRef, Measured n, Measured t) {
    return watsonEnthalpyPropagate(new double[] {tc.value(), tRef.value(), hRef.value(), n.value(), t.value()}, new double[] {tc.stdDev(), tRef.stdDev(), hRef.stdDev(), n.stdDev(), t.stdDev()}, null);
  }

  /**
   * Works out {@code pitzerEnthalpy} with standard deviations, for independent inputs.
   *
   * @param tc the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param omega the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param t the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated pitzerEnthalpy(Measured tc, Measured omega, Measured t) {
    return pitzerEnthalpyPropagate(new double[] {tc.value(), omega.value(), t.value()}, new double[] {tc.stdDev(), omega.stdDev(), t.stdDev()}, null);
  }

  /**
   * Works out {@code riedelEnthalpy} with standard deviations, for independent inputs.
   *
   * @param tc the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param pc the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param tb the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated riedelEnthalpy(Measured tc, Measured pc, Measured tb) {
    return riedelEnthalpyPropagate(new double[] {tc.value(), pc.value(), tb.value()}, new double[] {tc.stdDev(), pc.stdDev(), tb.stdDev()}, null);
  }

  /**
   * Works out {@code chenEnthalpy} with standard deviations, for independent inputs.
   *
   * @param tc the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param pc the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param tb the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated chenEnthalpy(Measured tc, Measured pc, Measured tb) {
    return chenEnthalpyPropagate(new double[] {tc.value(), pc.value(), tb.value()}, new double[] {tc.stdDev(), pc.stdDev(), tb.stdDev()}, null);
  }

  /**
   * Works out {@code lorentzSigma} with standard deviations, for independent inputs.
   *
   * @param sigmaI the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param sigmaJ the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated lorentzSigma(Measured sigmaI, Measured sigmaJ) {
    return lorentzSigmaPropagate(new double[] {sigmaI.value(), sigmaJ.value()}, new double[] {sigmaI.stdDev(), sigmaJ.stdDev()}, null);
  }

  /**
   * Works out {@code berthelotEpsilon} with standard deviations, for independent inputs.
   *
   * @param epsI the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param epsJ the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @param kIj the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated berthelotEpsilon(Measured epsI, Measured epsJ, Measured kIj) {
    return berthelotEpsilonPropagate(new double[] {epsI.value(), epsJ.value(), kIj.value()}, new double[] {epsI.stdDev(), epsJ.stdDev(), kIj.stdDev()}, null);
  }

  /**
   * Works out {@code recordEval} with standard deviations, for independent inputs.
   *
   * @param record the record
   * @param t the input and its standard deviation; use {@link Measured#exact(double)} for an exact input
   * @return the nominal value, standard deviation, gradient and warnings
   * @throws ChempropsException when the C library rejects an input
   */
  public static Propagated recordEval(ChempropsRecord record, Measured t) {
    return recordEvalPropagate(record, new double[] {t.value()}, new double[] {t.stdDev()}, null);
  }
  // END generated Measured overloads
}
