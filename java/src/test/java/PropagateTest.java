import com.ricemath.chemprops.ChemProps;
import com.ricemath.chemprops.ChempropsException;
import com.ricemath.chemprops.Measured;
import com.ricemath.chemprops.Propagated;
import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;
import java.util.logging.Logger;

/** Given measured inputs, when a Propagate method runs, then the result follows the C library. */
public final class PropagateTest {
  private PropagateTest() {}

  private static void check(boolean ok, String what) {
    if (!ok) {
      System.err.println("PropagateTest FAILED: " + what);
      System.exit(1);
    }
  }

  private static boolean close(double a, double b) {
    return Math.abs(a - b) <= 1e-9 * Math.max(1.0, Math.abs(b));
  }

  public static void main(String[] args) {
    // Scenario: Construct measured and exact inputs.
    Measured m = new Measured(2.5, 0.25);
    check(m.value() == 2.5 && m.stdDev() == 0.25, "record keeps value and std dev");
    check(Measured.exact(3.0).stdDev() == 0.0 && Measured.exact(3.0).value() == 3.0, "exact");
    // Scenario: Reject invalid standard deviations.
    for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
      try {
        new Measured(1.0, bad);
        check(false, "no exception for " + bad);
      } catch (ChempropsException e) {
        check(e.field().equals("std_dev") && e.kind() == ChempropsException.Kind.INVALID_INPUT, "kind " + e);
      }
    }
    // Scenario: Propagate independent and correlated inputs.
    double[] x = {400.0, 0.3};
    double[] u = {2.0, 0.02};
    Propagated a = ChemProps.jobackTcPropagate(x, u, null);
    Propagated b = ChemProps.jobackTcPropagate(x, u, new double[] {1, 0, 0, 1});
    check(a.isAvailable() && close(a.value(), ChemProps.jobackTc(x[0], x[1])), "nominal value");
    check(a.value() == b.value() && a.stdDev() == b.stdDev(), "omitted equals identity");
    double[] g = a.gradient();
    check(g.length == 2 && close(a.stdDev(), Math.hypot(g[0] * u[0], g[1] * u[1])), "independent std dev");
    double rho = 0.5;
    Propagated c = ChemProps.jobackTcPropagate(x, u, new double[] {1, rho, rho, 1});
    double var = g[0] * g[0] * u[0] * u[0] + g[1] * g[1] * u[1] * u[1] + 2 * rho * g[0] * g[1] * u[0] * u[1];
    check(close(c.stdDev(), Math.sqrt(var)), "correlated std dev");
    ChempropsException bm =
        expect(() -> ChemProps.jobackTcPropagate(x, u, new double[] {1, 2, 2, 1}));
    check(bm.field().equals("r") && bm.kind() == ChempropsException.Kind.INVALID_INPUT, "bad matrix " + bm);
    ChempropsException bs =
        expect(() -> ChemProps.jobackTcPropagate(x, new double[] {2.0, -0.02}, null));
    check(bs.field().equals("std_dev"), "bad std dev from C " + bs);
    // Scenario: Preserve native errors and output availability.
    ChempropsException ne = expect(() -> ChemProps.cgTcPropagate(new double[] {Double.NaN}, new double[] {0.0}, null));
    check(ne.kind() == ChempropsException.Kind.INVALID_INPUT && !ne.reason().isEmpty(), "native error " + ne);
    Propagated pole = ChemProps.cgPcPropagate(new double[] {-0.10022}, new double[] {0.0}, null);
    check(!pole.isAvailable(), "pole is unavailable");
    ChempropsException ue = expect(pole::value);
    check(ue.kind() == ChempropsException.Kind.NO_VALUE && !ue.reason().isEmpty(), "unavailable reason " + ue);
    check(expect(pole::stdDev).kind() == ChempropsException.Kind.NO_VALUE, "std dev of unavailable");
    check(pole.gradient().length == 1 && pole.warnings().isEmpty(), "other outputs stay readable");
    check(pole.toString().contains("unavailable"), "toString " + pole);
    Propagated ok = ChemProps.cgPcPropagate(new double[] {1.0}, new double[] {0.0}, null);
    check(ok.isAvailable() && ok.stdDev() == 0.0, "available output");
    // Scenario: Expose and log a propagation warning once.
    List<LogRecord> logs = new ArrayList<>();
    Logger logger = Logger.getLogger("com.ricemath.chemprops");
    logger.addHandler(
        new Handler() {
          @Override
          public void publish(LogRecord r) {
            logs.add(r);
          }

          @Override
          public void flush() {}

          @Override
          public void close() {}
        });
    Propagated w = ChemProps.cgTcPropagate(new double[] {1.2}, new double[] {0.5}, null);
    check(w.warnings().size() == 1 && w.warnings().get(0).startsWith("near_limit"), "warning " + w);
    check(w.toString().contains("near_limit"), "toString has warning " + w);
    long warned = logs.stream().filter(r -> r.getLevel() == Level.WARNING).count();
    check(warned == 1, "one WARNING log, got " + warned);
    ChemProps.cgTcPropagate(new double[] {5.0}, new double[] {0.0}, null);
    check(logs.size() == 1, "no log without a warning");
    System.out.println("PropagateTest ok");
  }

  private static ChempropsException expect(Runnable r) {
    try {
      r.run();
    } catch (ChempropsException e) {
      return e;
    }
    check(false, "expected an exception");
    return null;
  }
}
