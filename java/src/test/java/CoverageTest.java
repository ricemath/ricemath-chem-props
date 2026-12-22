import com.ricemath.chemprops.ChemProps;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Given each C function of the header, when this runs, then it has a Java method or a named reason. */
public final class CoverageTest {
  private CoverageTest() {}

  public static void main(String[] args) throws Exception {
    Fixtures fx = new Fixtures();
    String readme = Files.readString(fx.root.resolve("java/README.md"));
    int cut = readme.indexOf("## Functions without a Java method");
    if (cut < 0) {
      throw new AssertionError("java/README.md has no section 'Functions without a Java method'");
    }
    String listed = readme.substring(cut);
    Set<String> reasons = new HashSet<>();
    Matcher m = Pattern.compile("^- `(rm_chemprops_\\w+)`: (\\S.*)$", Pattern.MULTILINE).matcher(listed);
    while (m.find()) {
      reasons.add(m.group(1));
    }
    List<Fixtures.CFunction> header = Fixtures.header(fx.root);
    int methods = 0;
    int named = 0;
    List<String> missing = new java.util.ArrayList<>();
    for (Fixtures.CFunction f : header) {
      String base = f.name().substring("rm_chemprops_".length());
      boolean f32 = base.endsWith("_f32");
      String javaName = Fixtures.camel(f32 ? base.substring(0, base.length() - 4) : base);
      boolean found = false;
      for (Method m2 : ChemProps.class.getMethods()) {
        if (!m2.getName().equals(javaName)) {
          continue;
        }
        boolean hasFloat = false;
        for (Class<?> t : m2.getParameterTypes()) {
          hasFloat |= t == float.class || t == float[].class;
        }
        if (!f32 || hasFloat) {
          found = true;
        }
      }
      if (found) {
        methods++;
      } else if (reasons.contains(f.name())) {
        named++;
      } else {
        missing.add(f.name());
      }
    }
    for (String r : reasons) {
      if (header.stream().noneMatch(f -> f.name().equals(r))) {
        missing.add("README names " + r + ", which is not in the header");
      }
    }
    System.out.println("header functions " + header.size() + ", with a method " + methods + ", with a reason " + named);
    if (!missing.isEmpty() || header.size() < 100) {
      System.err.println("CoverageTest FAILED: " + missing);
      System.exit(1);
    }
    System.out.println("CoverageTest OK");
  }
}
