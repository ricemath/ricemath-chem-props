import java.io.ByteArrayOutputStream;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;

/** Given java/README.md, when it is read, then it holds the example, its output and an error example. */
public final class ReadmeTest {
  private ReadmeTest() {}

  public static void main(String[] args) throws Exception {
    Fixtures fx = new Fixtures();
    String readme = Files.readString(fx.root.resolve("java/README.md"));
    String source = Files.readString(fx.root.resolve("java/src/test/java/Example.java")).strip();
    PrintStream saved = System.out;
    ByteArrayOutputStream buffer = new ByteArrayOutputStream();
    System.setOut(new PrintStream(buffer, true, StandardCharsets.UTF_8));
    try {
      Example.main(new String[0]);
    } finally {
      System.setOut(saved);
    }
    String output = buffer.toString(StandardCharsets.UTF_8).strip();
    boolean ok = readme.contains(source) && readme.contains(output) && output.contains("error kind: INVALID_INPUT");
    for (Fixtures.CFunction f : Fixtures.header(fx.root)) {
      String base = f.name().substring("rm_chemprops_".length());
      if (base.endsWith("_f32") || base.equals("version") || java.util.Arrays.stream(com.ricemath.chemprops.ChemProps.class.getMethods()).noneMatch(m -> m.getName().equals(Fixtures.camel(base)))) {
        continue;
      }
      ok &= readme.contains("### " + Fixtures.camel(base) + "\n");
    }
    if (!ok) {
      System.err.println("ReadmeTest FAILED: java/README.md lacks the example, its output or a function");
      System.exit(1);
    }
    System.out.println("ReadmeTest OK");
  }
}
