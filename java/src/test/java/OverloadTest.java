import com.ricemath.chemprops.ChemProps;
import com.ricemath.chemprops.ChempropsException;
import com.ricemath.chemprops.Measured;
import com.ricemath.chemprops.Propagated;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;

/** Given Measured overloads, when they run, then they follow the plain and Propagate methods. */
public final class OverloadTest {
  private OverloadTest() {}

  private static void check(boolean ok, String what) {
    if (!ok) {
      System.err.println("OverloadTest FAILED: " + what);
      System.exit(1);
    }
  }

  private static String camel(String name) {
    StringBuilder out = new StringBuilder();
    boolean up = false;
    for (char c : name.toCharArray()) {
      if (c == '_') {
        up = true;
      } else {
        out.append(up ? Character.toUpperCase(c) : c);
        up = false;
      }
    }
    return out.toString();
  }

  private static Method find(String name, Class<?> type) {
    for (Method m : ChemProps.class.getMethods()) {
      if (m.getName().equals(name) && m.getParameterCount() > 0) {
        boolean all = true;
        for (Class<?> p : m.getParameterTypes()) {
          all &= p == type;
        }
        if (all) {
          return m;
        }
      }
    }
    return null;
  }

  public static void main(String[] args) throws Exception {
    // Scenario: Replay the uncertainty reference table (exact inputs, so only value and gradient).
    int rows = 0;
    for (String line : Files.readAllLines(Path.of(args[0]))) {
      String[] f = line.split("\t");
      if (line.startsWith("#") || !f[0].endsWith("_propagate")) {
        continue;
      }
      String name = camel(f[0].substring(0, f[0].length() - "_propagate".length()));
      int n = Integer.parseInt(f[1]);
      Method over = find(name, Measured.class);
      Method plain = find(name, double.class);
      if (over == null || plain == null) {
        continue; // a record or a function with an array input
      }
      Object[] exact = new Object[n];
      Object[] nominal = new Object[n];
      double[] x = new double[n];
      for (int i = 0; i < n; i++) {
        x[i] = Double.parseDouble(f[2 + i]);
        exact[i] = Measured.exact(x[i]);
        nominal[i] = x[i];
      }
      double value = Double.parseDouble(f[2 + n]);
      Propagated p = (Propagated) over.invoke(null, exact);
      check(p.isAvailable() && p.stdDev() == 0.0, name + " all exact gives zero std dev");
      check(Math.abs(p.value() - value) <= 1e-9 * Math.max(1e-300, Math.abs(value)), name + " value");
      for (int i = 0; i < n; i++) {
        double g = Double.parseDouble(f[3 + n + i]);
        check(Math.abs(p.gradient()[i] - g) <= 1e-7 * Math.max(1e-300, Math.abs(g)) + 1e-300, name + " grad " + i);
      }
      double base = (Double) plain.invoke(null, nominal);
      check(Double.doubleToLongBits(base) == Double.doubleToLongBits(p.value()), name + " bits");
      rows++;
    }
    check(rows >= 30, "replayed rows " + rows);
    // Scenario: Handle exact inputs and temperature differences (mixed inputs).
    Propagated a = ChemProps.jobackTc(Measured.exact(400.0), new Measured(0.3, 0.02));
    Propagated b = ChemProps.jobackTcPropagate(new double[] {400.0, 0.3}, new double[] {0.0, 0.02}, null);
    check(a.value() == b.value() && a.stdDev() == b.stdDev() && a.stdDev() > 0.0, "mixed inputs");
    // Scenario: Distinguish near limits from invalid nominal inputs.
    try {
      ChemProps.jobackTc(Measured.exact(-400.0), Measured.exact(0.3));
      check(false, "invalid nominal input accepted");
    } catch (ChempropsException e) {
      check(e.field() != null, "invalid input names the field");
    }
    // Scenario: Preserve plain Java calls.
    check(ChemProps.cgTc(1.0) == ChemProps.cgTc((double) 1.0f), "plain double call");
    check(ChemProps.cgTc(1.0f) == ChemProps.cgTc(1.0f), "plain float call");
    System.out.println("OverloadTest ok");
  }
}
