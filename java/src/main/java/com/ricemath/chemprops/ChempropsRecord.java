package com.ricemath.chemprops;

/**
 * A numeric record from {@link ChemProps#parseRecord(String)}.
 *
 * @param form the form number of the record
 * @param count how many coefficients are in use
 * @param tmin the lowest temperature, in K
 * @param tmax the highest temperature, in K
 * @param coefficients the eight coefficient slots, in the units of the caller
 */
public record ChempropsRecord(int form, long count, double tmin, double tmax, double[] coefficients) {
  /** Checks the length of the coefficients and keeps a copy. */
  public ChempropsRecord {
    if (coefficients.length != 8) {
      throw new IllegalArgumentException("coefficients must have 8 slots");
    }
    coefficients = coefficients.clone();
  }

  /**
   * Returns a copy of the coefficients.
   *
   * @return the eight coefficient slots
   */
  @Override
  public double[] coefficients() {
    return coefficients.clone();
  }
}
