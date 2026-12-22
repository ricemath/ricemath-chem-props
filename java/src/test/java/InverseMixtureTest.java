import com.ricemath.chemprops.ChemProps;
import com.ricemath.chemprops.ChempropsException;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/** Given reference rows, when Java calls C, then values and invalid-input errors agree. */
public final class InverseMixtureTest {
  private InverseMixtureTest() {}

  private static double[] numbers(String text) {
    return Arrays.stream(text.split(" ")).mapToDouble(Double::parseDouble).toArray();
  }

  private static double invoke(String name, List<Object> args) throws Exception {
    Class<?>[] types = args.stream().map(a -> a instanceof double[] ? double[].class : double.class)
        .toArray(Class<?>[]::new);
    Method method = ChemProps.class.getMethod(Fixtures.camel(name), types);
    try {
      return ((Number) method.invoke(null, args.toArray())).doubleValue();
    } catch (InvocationTargetException e) {
      if (e.getCause() instanceof ChempropsException error) {
        throw error;
      }
      throw e;
    }
  }

  /** Run all new reference rows and reject one invalid input for each function. */
  public static void main(String[] args) throws Exception {
    Fixtures fx = new Fixtures();
    int count = 0;
    for (String file : List.of("inverse", "mixture")) {
      for (String line : Files.readAllLines(fx.root.resolve("tests/data/" + file + ".tsv"))) {
        if (line.startsWith("#") || line.isBlank()) {
          continue;
        }
        String[] f = line.split("\t");
        List<Object> inputs = new ArrayList<>();
        double want;
        double tolerance;
        if (file.equals("inverse")) {
          double[] p = numbers(f[1]);
          int n = f[0].startsWith("wagner") || f[0].contains("102") || f[0].contains("105") ? 4 : 5;
          inputs.add(Arrays.copyOf(p, n));
          for (int i = n; i < p.length; i++) {
            inputs.add(p[i]);
          }
          inputs.add(Double.parseDouble(f[3]));
          inputs.add(Double.parseDouble(f[4]));
          inputs.add(Double.parseDouble(f[5]));
          want = Double.parseDouble(f[2]);
          tolerance = 1e-8 * want;
        } else {
          if (f[0].startsWith("kay")) {
            inputs.add(numbers(f[1]));
            inputs.add(numbers(f[2]));
          } else {
            inputs.add(Double.parseDouble(f[1]));
            inputs.add(Double.parseDouble(f[2]));
            if (!f[3].equals("-")) {
              inputs.add(Double.parseDouble(f[3]));
            }
          }
          want = Double.parseDouble(f[4]);
          tolerance = 4 * Math.ulp(1.0) * Math.max(Math.abs(want), 1e-300);
        }
        double got = invoke(f[0], inputs);
        String marker = "<!-- expansion: " + f[0] + " " + String.format(java.util.Locale.ROOT, "%.6f", got) + " -->";
        if (!Files.readString(fx.root.resolve("java/README.md")).contains(marker)) {
          // Each function documents its first reference row as an example.
          String first = Files.readString(fx.root.resolve("tests/data/" + file + ".tsv"));
          if (first.indexOf(f[0] + "\t") == first.indexOf(line)) {
            throw new AssertionError("documented example output: " + marker);
          }
        }
        if (Math.abs(got - want) > tolerance) {
          throw new AssertionError(line + ": " + got);
        }
        if (file.equals("inverse")) {
          inputs.set(inputs.size() - 2, 0.0);
        } else if (f[0].startsWith("kay")) {
          inputs.set(0, new double[0]);
        } else {
          inputs.set(0, -1.0);
        }
        try {
          invoke(f[0], inputs);
          throw new AssertionError("invalid input accepted: " + f[0]);
        } catch (ChempropsException expected) {
          if (expected.kind() != ChempropsException.Kind.INVALID_INPUT) {
            throw new AssertionError("wrong error", expected);
          }
        }
        count++;
      }
    }
    if (count != 67) {
      throw new AssertionError("missing reference rows: " + count);
    }
    if (ChemProps.lorentzSigma(3.0f, 4.0f) != 3.5f) {
      throw new AssertionError("float overload");
    }
    System.out.println("InverseMixtureTest OK: " + count + " reference and invalid rows");
  }
}
