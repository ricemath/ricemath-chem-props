package com.ricemath.chemprops;

import java.util.Arrays;
import java.util.List;

/**
 * The result of a propagation call. When the C library reports that the output does not exist, the
 * result is not available: {@link #value()} and {@link #stdDev()} throw, while {@link #gradient()}
 * and {@link #warnings()} stay readable.
 *
 * @param value the nominal value; read it with {@link #value()}
 * @param stdDev the standard deviation; read it with {@link #stdDev()}
 * @param gradient the partial derivatives, one for each input, NaN when the output is unavailable
 * @param warnings the warnings of the C library, for example {@code near_limit: t}
 * @param unavailable the reason that the output is unavailable, or {@code null}
 */
public record Propagated(
    double value,
    double stdDev,
    double[] gradient,
    List<String> warnings,
    ChempropsException unavailable) {

  /**
   * Tells if the output exists.
   *
   * @return true when value and standard deviation can be read
   */
  public boolean isAvailable() {
    return unavailable == null;
  }

  /**
   * Returns the nominal value.
   *
   * @return the value
   * @throws ChempropsException when the output is unavailable
   */
  @Override
  public double value() {
    if (unavailable != null) {
      throw unavailable;
    }
    return value;
  }

  /**
   * Returns the standard deviation.
   *
   * @return the standard deviation
   * @throws ChempropsException when the output is unavailable
   */
  @Override
  public double stdDev() {
    if (unavailable != null) {
      throw unavailable;
    }
    return stdDev;
  }

  @Override
  public String toString() {
    String head =
        unavailable == null
            ? value + " +/- " + stdDev
            : "unavailable: " + unavailable.reason();
    return head + " gradient " + Arrays.toString(gradient) + (warnings.isEmpty() ? "" : " warnings " + warnings);
  }
}
