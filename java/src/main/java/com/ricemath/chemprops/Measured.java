package com.ricemath.chemprops;

/**
 * A value with its standard deviation.
 *
 * @param value the value
 * @param stdDev the standard deviation: finite and not negative; 0 is an exact input
 */
public record Measured(double value, double stdDev) {
  /** Checks the standard deviation. */
  public Measured {
    if (!Double.isFinite(stdDev) || stdDev < 0.0) {
      throw new ChempropsException(
          ChempropsException.Kind.INVALID_INPUT,
          -1,
          "std_dev",
          "must be finite and not negative",
          0,
          0,
          0,
          0,
          0.0,
          0.0);
    }
  }

  /**
   * Makes an exact input.
   *
   * @param value the value
   * @return the value with a standard deviation of 0
   */
  public static Measured exact(double value) {
    return new Measured(value, 0.0);
  }
}
