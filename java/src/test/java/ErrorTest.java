import com.ricemath.chemprops.ChemProps;
import com.ricemath.chemprops.ChempropsException;
import java.io.IOException;
import java.util.ArrayList;
import java.util.Map;

/** Given input that the C library rejects, when a method is called, then an exception names the kind. */
public final class ErrorTest {
  private ErrorTest() {}

  private static void check(boolean ok, String what) {
    if (!ok) {
      System.err.println("ErrorTest FAILED: " + what);
      System.exit(1);
    }
  }

  public static void main(String[] args) throws Exception {
    if (args.length > 0 && args[0].equals("child")) {
      try {
        ChemProps.version();
        System.out.println("loaded");
      } catch (UnsatisfiedLinkError e) {
        e.printStackTrace(System.out);
      }
      return;
    }
    ChempropsException e =
        expect(() -> ChemProps.antoinePressure(Double.NaN, 1500.0, -60.0, 300.0));
    check(e.kind() == ChempropsException.Kind.INVALID_INPUT, "kind " + e.kind());
    check(e.field().equals("a") && e.position() == 0, "field " + e.field() + " position " + e.position());
    check(!e.reason().isEmpty() && e.getMessage().contains("INVALID_INPUT"), "message " + e.getMessage());
    ChempropsException f = expect(() -> ChemProps.antoinePressure(4.5f, 1500.0f, -60.0f, Float.NaN));
    check(f.field().equals("t") && f.position() == 3, "f32 field " + f.field());
    ChempropsException g = expect(() -> ChemProps.parseRecord("only;three;fields"));
    check(g.kind() == ChempropsException.Kind.INVALID_INPUT && g.field().equals("fields"), "parse " + g.getMessage());
    check(g.expected().isPresent() || g.found().isPresent() || !g.reason().isEmpty(), "detail fields");
    check(ChemProps.parseRecord("# a comment").isEmpty(), "comment line");
    // A no-value result of the fixtures names the kind NO_VALUE.
    Fixtures fx = new Fixtures();
    Map<String, Fixtures.CFunction> header = ReplayTest.headerMap(fx, false);
    boolean seen = false;
    for (String[] row : fx.table("values.tsv")) {
      if (row[5].equals("NoValue")) {
        ReplayTest.Outcome o = ReplayTest.run(fx, header, row, false);
        check(!o.ok() && o.error().kind() == ChempropsException.Kind.NO_VALUE, "NoValue row " + row[0]);
        seen = true;
        break;
      }
    }
    check(seen, "no NoValue row");
    // An array of the wrong length does not reach C.
    try {
      ChemProps.dippr100(new double[2], 300.0);
      check(false, "short array accepted");
    } catch (IllegalArgumentException ok) {
      check(ok.getMessage().contains("c needs 5"), ok.getMessage());
    }
    // The process goes on: a valid call still works.
    check(ChemProps.antoinePressure(4.5, 1500.0, -60.0, 300.0) > 0.0, "call after error");
    check(ChemProps.isInchikey("AAAAAAAAAAAAAA-BBBBBBBBBB-N"), "inchikey");
    check(!ChemProps.isInchikey("nope"), "not an inchikey");
    check(!ChemProps.version().isEmpty(), "version");
    loaderMessage("-Dricemath.chem-props.lib=/nonexistent/none.so");
    // Given a platform that the jar does not hold, when the loader runs, then the error names it.
    String text = loaderMessage("-Dos.arch=riscv64");
    check(text.contains("linux-riscv64") || text.contains("-riscv64"), "platform in message: " + text);
    // Given a platform without a native linker, the library loader still gives its own message.
    String unsupported = loaderMessage("-Dos.arch=sparcv9");
    check(unsupported.contains("sparcv9"), "platform in message: " + unsupported);
    check(!unsupported.contains("ExceptionInInitializerError"), "initializer error: " + unsupported);
    // Given an explicit usable library but no native linker, the error preserves the linker cause.
    String library = System.getProperty("ricemath.chem-props.lib");
    if (library != null) {
      String linker = loaderMessage("-Dos.arch=sparcv9", "-Dricemath.chem-props.lib=" + library);
      check(linker.contains("UnsatisfiedLinkError") && linker.contains("sparcv9"),
          "linker message: " + linker);
      check(linker.contains("Caused by: java.lang.UnsupportedOperationException"),
          "linker cause: " + linker);
      check(!linker.contains("ExceptionInInitializerError"), "initializer error: " + linker);
    }
    System.out.println("ErrorTest OK");
  }

  private static String loaderMessage(String... options) throws IOException, InterruptedException {
    String javaBin = ProcessHandle.current().info().command().orElse("java");
    ArrayList<String> cmd = new ArrayList<>();
    cmd.add(javaBin);
    cmd.add("--enable-native-access=ALL-UNNAMED");
    java.util.Collections.addAll(cmd, options);
    cmd.add("-cp");
    cmd.add(System.getProperty("java.class.path"));
    cmd.add("ErrorTest");
    cmd.add("child");
    ProcessBuilder pb = new ProcessBuilder(cmd);
    pb.environment().remove("RICEMATH_CHEM_PROPS_LIB");
    pb.environment().remove("LD_LIBRARY_PATH");
    pb.redirectErrorStream(true);
    Process p = pb.start();
    String text = new String(p.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
    p.waitFor();
    if (text.trim().equals("loaded")) {
      // A bad property falls back to the library packed in the jar, which must then hold a native folder.
      check(ErrorTest.class.getClassLoader().getResource("native") != null, "loaded without a packed library");
      return text;
    }
    String os = System.getProperty("os.name", "").toLowerCase(java.util.Locale.ROOT);
    String file = os.contains("win") ? "ricemath_chem_props_capi.dll"
        : os.contains("mac") ? "libricemath_chem_props_capi.dylib"
        : "libricemath_chem_props_capi.so";
    check(text.contains("ricemath.chem-props.lib") && text.contains(file),
        "loader message: " + text);
    return text;
  }

  private static ChempropsException expect(Runnable call) {
    try {
      call.run();
    } catch (ChempropsException e) {
      return e;
    }
    throw new AssertionError("no exception");
  }
}
