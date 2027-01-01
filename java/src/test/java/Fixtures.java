import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Reads the repository test files and the C header for the Java tests. */
final class Fixtures {
  /** One parameter of a C function. */
  record Param(String type, boolean pointer, String name) {}

  /** One C function of the header. */
  record CFunction(String name, List<Param> params) {}

  final Map<String, Map<String, String>> cases = new HashMap<>();
  final Map<String, String> records = new HashMap<>();
  final Path root;

  Fixtures() throws IOException {
    root = Path.of(System.getProperty("chemprops.root", "."));
    for (String[] f : table("cases.tsv")) {
      cases.computeIfAbsent(f[0], k -> new HashMap<>()).put(f[1], f[2]);
    }
    for (String line : Files.readAllLines(root.resolve("tests/fixtures/records.tsv"))) {
      if (!line.startsWith("#") && !line.startsWith("record\t")) {
        int tab = line.indexOf('\t');
        records.put(line.substring(0, tab), line.substring(tab + 1));
      }
    }
  }

  List<String[]> table(String name) throws IOException {
    List<String[]> rows = new ArrayList<>();
    boolean head = true;
    for (String line : Files.readAllLines(root.resolve("tests/fixtures/" + name))) {
      if (line.startsWith("#") || line.isEmpty()) {
        continue;
      }
      if (head) {
        head = false;
        continue;
      }
      rows.add(line.split("\t", -1));
    }
    return rows;
  }

  static double number(String s) {
    return switch (s) {
      case "-", "nan" -> Double.NaN;
      case "inf" -> Double.POSITIVE_INFINITY;
      case "-inf" -> Double.NEGATIVE_INFINITY;
      default -> Double.parseDouble(s);
    };
  }

  static double[] list(String s) {
    if (s == null || s.equals("-")) {
      return new double[0];
    }
    String[] parts = s.split(",");
    double[] out = new double[parts.length];
    for (int i = 0; i < parts.length; i++) {
      out[i] = number(parts[i]);
    }
    return out;
  }

  /** Returns every function of the C header, in file order. */
  static List<CFunction> header(Path root) throws IOException {
    String text = Files.readString(root.resolve("capi/include/ricemath_chemprops.h"));
    Matcher m =
        Pattern.compile("^(?:const char \\*|int32_t )(rm_chemprops_\\w+)\\((.*?)\\);", Pattern.MULTILINE)
            .matcher(text);
    List<CFunction> out = new ArrayList<>();
    Pattern param = Pattern.compile("(?:const )?(\\w+)\\s*(\\*?)\\s*(\\w+)");
    while (m.find()) {
      if (m.group(1).endsWith("_ratio") || m.group(1).endsWith("_i64")) {
        // The exact-number forms of this language come with its own task.
        continue;
      }
      List<Param> params = new ArrayList<>();
      if (!m.group(2).equals("void")) {
        for (String p : m.group(2).split(",")) {
          Matcher pm = param.matcher(p.trim());
          if (!pm.matches()) {
            throw new IllegalStateException("cannot read parameter " + p);
          }
          params.add(new Param(pm.group(1), !pm.group(2).isEmpty(), pm.group(3)));
        }
      }
      out.add(new CFunction(m.group(1), params));
    }
    return out;
  }

  static String camel(String snake) {
    String[] p = snake.split("_");
    StringBuilder b = new StringBuilder(p[0]);
    for (int i = 1; i < p.length; i++) {
      b.append(Character.toUpperCase(p[i].charAt(0)));
      b.append(p[i].substring(1));
    }
    return b.toString();
  }
}
