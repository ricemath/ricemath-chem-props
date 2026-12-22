import com.ricemath.chemprops.ChemProps;
import com.ricemath.chemprops.ChempropsException;

/** The example of java/README.md. */
public final class Example {
  private Example() {}

  public static void main(String[] args) {
    double pressure = ChemProps.antoinePressure(4.0, 1200.0, -50.0, 300.0);
    System.out.println("vapor pressure: " + pressure);
    try {
      ChemProps.antoinePressure(4.0, 1200.0, -50.0, Double.NaN);
    } catch (ChempropsException e) {
      System.out.println("error kind: " + e.kind());
      System.out.println("error field: " + e.field());
      System.out.println("error reason: " + e.reason());
    }
  }
}
