import com.ricemath.chemprops.ChemProps;
import com.ricemath.chemprops.Measured;
import com.ricemath.chemprops.Propagated;

/** The uncertainty example of java/README.md. */
public final class UncertainExample {
  private UncertainExample() {}

  public static void main(String[] args) {
    double plain = ChemProps.antoinePressure(4.0, 1200.0, -50.0, 300.0);
    Propagated measured =
        ChemProps.antoinePressure(
            Measured.exact(4.0), Measured.exact(1200.0), Measured.exact(-50.0), new Measured(300.0, 0.5));
    System.out.println("same nominal bits: " + (Double.doubleToRawLongBits(plain) == Double.doubleToRawLongBits(measured.value())));
    System.out.println("has standard deviation: " + (measured.stdDev() > 0.0));
  }
}
