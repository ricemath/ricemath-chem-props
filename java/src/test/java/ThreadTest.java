import com.ricemath.chemprops.ChemProps;
import com.ricemath.chemprops.ChempropsException;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicInteger;

/** Given 4 threads, when they call the library, then each result equals the serial result. */
public final class ThreadTest {
  private ThreadTest() {}

  private static double one(int i) {
    double t = 250.0 + i % 100;
    double a = ChemProps.antoinePressure(4.5, 1500.0, -60.0, t);
    double b = ChemProps.dippr100(new double[] {1.0, 0.5, 0.25, 0.125, 0.0625}, t);
    double c = ChemProps.nasa7CpR(new double[] {3.5, 0.001, 0.0, 0.0, 0.0, 0.0, 0.0}, t);
    double d = ChemProps.jobackViscosity(30.0, new double[] {500.0, -2.0}, t);
    try {
      ChemProps.antoinePressure(Double.NaN, 1.0, 1.0, t);
      return Double.NaN;
    } catch (ChempropsException e) {
      return e.field().equals("a") ? a + b + c + d : Double.NaN;
    }
  }

  public static void main(String[] args) throws Exception {
    int n = 400;
    double[] serial = new double[n];
    for (int i = 0; i < n; i++) {
      serial[i] = one(i);
    }
    AtomicInteger bad = new AtomicInteger();
    List<Thread> threads = new ArrayList<>();
    for (int k = 0; k < 4; k++) {
      final int start = k;
      Thread th =
          new Thread(
              () -> {
                for (int r = 0; r < 5; r++) {
                  for (int i = 0; i < n; i++) {
                    int j = (i + start * 37 + r) % n;
                    if (Double.doubleToLongBits(one(j)) != Double.doubleToLongBits(serial[j])) {
                      bad.incrementAndGet();
                    }
                  }
                }
              });
      threads.add(th);
      th.start();
    }
    for (Thread th : threads) {
      th.join();
    }
    if (bad.get() != 0) {
      System.err.println("ThreadTest FAILED: " + bad.get() + " different results");
      System.exit(1);
    }
    System.out.println("ThreadTest OK (4 threads)");
  }
}
