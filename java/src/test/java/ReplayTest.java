import com.ricemath.chemprops.ChemProps;
import com.ricemath.chemprops.ChempropsException;
import com.ricemath.chemprops.ChempropsRecord;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/** Given the repository test files, when each row is replayed through Java, then it agrees. */
public final class ReplayTest {
  private ReplayTest() {}

  /** The outcome of one row. */
  record Outcome(boolean ok, double[] values, ChempropsException error) {}

  /** Runs one row; returns the output values or the error. */
  static Outcome run(Fixtures fx, Map<String, Fixtures.CFunction> header, String[] row, boolean f32)
      throws ReflectiveOperationException {
    String key = row[0];
    Map<String, String> c = fx.cases.get(row[1]);
    double t = Fixtures.number(row[2]);
    double[] x = Fixtures.list(row[3]);
    Class<?> scalar = f32 ? float.class : double.class;
    try {
      if (key.equals("parse_record")) {
        ChempropsRecord rec = ChemProps.parseRecord(fx.records.get(c.get("record"))).orElseThrow();
        double[] v = new double[10];
        v[0] = rec.tmin();
        v[1] = rec.tmax();
        System.arraycopy(rec.coefficients(), 0, v, 2, 8);
        return new Outcome(true, v, null);
      }
      if (key.equals("record_eval")) {
        ChempropsRecord rec = ChemProps.parseRecord(fx.records.get(c.get("record"))).orElseThrow();
        double y = f32 ? ChemProps.recordEval(rec, (float) t) : ChemProps.recordEval(rec, t);
        return new Outcome(true, new double[] {y}, null);
      }
      List<Object> args = new ArrayList<>();
      List<Class<?>> types = new ArrayList<>();
      if (key.equals("group_sum")) {
        args.add(shape(Fixtures.list(c.get("counts")), f32));
        args.add(shape(Fixtures.list(c.get("values")), f32));
        types.add(scalar.arrayType());
        types.add(scalar.arrayType());
      } else {
        int xi = 0;
        for (Fixtures.Param p : header.get(key).params()) {
          if (p.name().equals("out") || p.name().equals("detail")) {
            continue;
          }
          if (p.pointer()) {
            args.add(shape(Fixtures.list(c.get(p.name())), f32));
            types.add(scalar.arrayType());
            continue;
          }
          double v;
          if (p.name().equals("t")) {
            v = t;
          } else if (c.containsKey(p.name())) {
            v = Fixtures.list(c.get(p.name()))[0];
          } else {
            v = x[xi++];
          }
          args.add(f32 ? (Object) (float) v : (Object) v);
          types.add(scalar);
        }
      }
      Method m = ChemProps.class.getMethod(Fixtures.camel(key), types.toArray(new Class<?>[0]));
      Number y = (Number) m.invoke(null, args.toArray());
      return new Outcome(true, new double[] {y.doubleValue()}, null);
    } catch (InvocationTargetException e) {
      if (e.getCause() instanceof ChempropsException ce) {
        return new Outcome(false, null, ce);
      }
      throw e;
    } catch (ChempropsException ce) {
      return new Outcome(false, null, ce);
    }
  }

  private static Object shape(double[] v, boolean f32) {
    if (!f32) {
      return v;
    }
    float[] out = new float[v.length];
    for (int i = 0; i < v.length; i++) {
      out[i] = (float) v[i];
    }
    return out;
  }

  static Map<String, Fixtures.CFunction> headerMap(Fixtures fx, boolean f32) throws java.io.IOException {
    Map<String, Fixtures.CFunction> map = new HashMap<>();
    for (Fixtures.CFunction f : Fixtures.header(fx.root)) {
      String base = f.name().substring("rm_chemprops_".length());
      if (f32 == base.endsWith("_f32")) {
        map.put(f32 ? base.substring(0, base.length() - 4) : base, f);
      }
    }
    return map;
  }

  /** Replays one table; returns the failure messages. */
  static List<String> replay(Fixtures fx, String file, boolean f32, int[] counts) throws Exception {
    Map<String, Fixtures.CFunction> header = headerMap(fx, f32);
    double eps = Math.scalb(1.0, f32 ? -23 : -52);
    List<String> failures = new ArrayList<>();
    for (String[] row : fx.table(file)) {
      Outcome o = run(fx, header, row, f32);
      counts[0]++;
      String at = file + " " + row[0] + " case " + row[1] + " t " + row[2] + " x " + row[3] + " i " + row[4];
      if (!row[5].equals("-")) {
        counts[1]++;
        if (o.ok()) {
          failures.add(at + ": expected error " + row[5] + ", got a value");
        } else if (row[5].startsWith("InvalidInput:")) {
          String field = row[5].substring("InvalidInput:".length());
          if (o.error().kind() != ChempropsException.Kind.INVALID_INPUT || !o.error().field().equals(field)) {
            failures.add(at + ": expected " + row[5] + ", got " + o.error().getMessage());
          }
        } else if (o.error().kind() != ChempropsException.Kind.NO_VALUE) {
          failures.add(at + ": expected NoValue, got " + o.error().getMessage());
        }
        continue;
      }
      if (!o.ok()) {
        failures.add(at + ": unexpected " + o.error().getMessage());
        continue;
      }
      int i = row[4].equals("-") ? 0 : Integer.parseInt(row[4]);
      double want = Fixtures.number(row[6]);
      double scale = Fixtures.number(row[7]);
      double k = Fixtures.number(row[8]);
      double y = o.values()[i];
      if (!(Math.abs(y - want) <= k * eps * scale)) {
        failures.add(at + ": got " + y + " oracle " + want + " bound " + k * eps * scale);
      }
    }
    return failures;
  }

  // Given expansion references, when both overloads run, then values and rejected inputs agree.
  static void expansion(Fixtures fx) throws Exception {
    int count = 0;
    String page = java.nio.file.Files.readString(fx.root.resolve("java/README.md"));
    java.util.Set<String> examples = new java.util.HashSet<>();
    for (boolean single : new boolean[] {false, true}) {
      Class<?> scalar = single ? float.class : double.class;
      for (String file : List.of("inverse", "mixture")) {
        for (String line : java.nio.file.Files.readAllLines(fx.root.resolve("tests/data/" + file + ".tsv"))) {
          if (line.startsWith("#") || line.isBlank()) continue;
          String[] f = line.split("\t");
          List<Object> values = new ArrayList<>();
          List<Class<?>> types = new ArrayList<>();
          boolean inverse = file.equals("inverse");
          if (inverse || f[0].startsWith("kay_")) {
            double[] a = Fixtures.list(f[1].replace(' ', ','));
            int n = inverse ? (f[0].startsWith("wagner") || f[0].matches("dippr_10[25]_.*") ? 4 : 5) : a.length;
            values.add(shape(java.util.Arrays.copyOf(a, n), single));
            types.add(scalar.arrayType());
            if (!inverse) {
              values.add(shape(Fixtures.list(f[2].replace(' ', ',')), single));
              types.add(scalar.arrayType());
            } else {
              for (int i = n; i < a.length; i++) {
                values.add(single ? (Object) (float) a[i] : (Object) a[i]);
                types.add(scalar);
              }
            }
          }
          int first = inverse ? 3 : f[0].startsWith("kay_") ? 4 : 1;
          int end = inverse ? 6 : f[3].equals("-") ? 3 : 4;
          for (int i = first; i < end; i++) {
            double v = Double.parseDouble(f[i]);
            values.add(single ? (Object) (float) v : (Object) v);
            types.add(scalar);
          }
          Method m = ChemProps.class.getMethod(Fixtures.camel(f[0]), types.toArray(new Class<?>[0]));
          double got = ((Number) m.invoke(null, values.toArray())).doubleValue();
          double want = Double.parseDouble(f[inverse ? 2 : 4]);
          double eps = Math.scalb(1.0, single ? -23 : -52);
          double tolerance = inverse ? (single ? 1e-5 : 1e-8) * want : 4 * eps * Math.max(Math.abs(want), 1e-300);
          if (!(Math.abs(got - want) <= tolerance)) throw new AssertionError(line + ": " + got);
          values.set(0, types.get(0).isArray() ? shape(new double[] {Double.NaN}, single)
              : single ? (Object) Float.NaN : (Object) Double.NaN);
          try {
            m.invoke(null, values.toArray());
            throw new AssertionError("invalid input accepted: " + f[0]);
          } catch (InvocationTargetException e) {
            if (!(e.getCause() instanceof ChempropsException || e.getCause() instanceof IllegalArgumentException)) throw e;
          }
          if (!single && examples.add(f[0])) {
            String output = String.format(java.util.Locale.ROOT, "%.6f", got);
            if (!page.contains("\n" + output + "\n")) throw new AssertionError("page output missing: " + f[0]);
          }
          count++;
        }
      }
    }
    if (count != 134) throw new AssertionError("expansion rows: " + count);
    System.out.println("expansion references and invalid inputs: " + count + " passed");
  }

  public static void main(String[] args) throws Exception {
    Fixtures fx = new Fixtures();
    expansion(fx);
    List<String> failures = new ArrayList<>();
    int[] c64 = new int[2];
    int[] c32 = new int[2];
    failures.addAll(replay(fx, "values.tsv", false, c64));
    failures.addAll(replay(fx, "values_f32.tsv", true, c32));
    System.out.println("replay f64 rows " + c64[0] + " error rows " + c64[1]);
    System.out.println("replay f32 rows " + c32[0] + " error rows " + c32[1]);
    if (c64[0] < 1000 || c32[0] < 1000 || c64[1] == 0) {
      failures.add("too few rows replayed");
    }
    if (!failures.isEmpty()) {
      failures.stream().limit(20).forEach(System.err::println);
      System.err.println("ReplayTest FAILED: " + failures.size() + " rows");
      System.exit(1);
    }
    System.out.println("ReplayTest OK");
  }
}
