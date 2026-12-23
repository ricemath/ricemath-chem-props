package com.ricemath.chemprops;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.SymbolLookup;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;

/** Finds and loads the C library once. */
@SuppressWarnings("restricted")
final class Library {
  static final String PROPERTY = "ricemath.chem-props.lib";
  static final String ENVIRONMENT = "RICEMATH_CHEM_PROPS_LIB";
  private static final String BASE = "ricemath_chem_props_capi";

  private Library() {}

  /** Holder: the library loads when first used. */
  private static final class Holder {
    static final SymbolLookup LOOKUP = load();
  }

  static SymbolLookup lookup() {
    return Holder.LOOKUP;
  }

  static String fileName() {
    String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
    if (os.contains("win")) {
      return BASE + ".dll";
    }
    if (os.contains("mac") || os.contains("darwin")) {
      return "lib" + BASE + ".dylib";
    }
    return "lib" + BASE + ".so";
  }

  private static String platform() {
    String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
    String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
    String family = os.contains("win") ? "windows" : os.contains("mac") ? "macos" : "linux";
    String normal = arch;
    if (arch.equals("amd64") || arch.equals("x86-64") || arch.equals("x64")) {
      normal = "x86_64";
    } else if (arch.equals("arm64")) {
      normal = "aarch64";
    }
    return family + "-" + normal;
  }

  private static SymbolLookup load() {
    List<String> faults = new ArrayList<>();
    String name = fileName();
    String property = System.getProperty(PROPERTY);
    if (property != null && !property.isEmpty()) {
      SymbolLookup found = tryPath(Path.of(property), faults);
      if (found != null) {
        return found;
      }
    }
    String environment = System.getenv(ENVIRONMENT);
    if (environment != null && !environment.isEmpty()) {
      SymbolLookup found = tryPath(Path.of(environment), faults);
      if (found != null) {
        return found;
      }
    }
    SymbolLookup packed = tryResource(name, faults);
    if (packed != null) {
      return packed;
    }
    try {
      return SymbolLookup.libraryLookup(name, Arena.global());
    } catch (IllegalArgumentException | UnsatisfiedLinkError e) {
      faults.add("system library path: " + e.getMessage());
    }
    throw new UnsatisfiedLinkError(
        "cannot load the chemprops C library "
            + name
            + " for the platform "
            + platform()
            + " (the jar holds no native/"
            + platform()
            + "/"
            + name
            + "). Set the system property "
            + PROPERTY
            + " or the environment variable "
            + ENVIRONMENT
            + " to the file "
            + name
            + ". Tried: "
            + String.join("; ", faults));
  }

  private static SymbolLookup tryPath(Path path, List<String> faults) {
    try {
      return SymbolLookup.libraryLookup(path.toAbsolutePath(), Arena.global());
    } catch (IllegalArgumentException | UnsatisfiedLinkError e) {
      faults.add(path + ": " + e.getMessage());
      return null;
    }
  }

  private static SymbolLookup tryResource(String name, List<String> faults) {
    String resource = "/native/" + platform() + "/" + name;
    try (InputStream in = Library.class.getResourceAsStream(resource)) {
      if (in == null) {
        return null;
      }
      Path dir = Files.createTempDirectory("chemprops");
      Path file = dir.resolve(name);
      Files.copy(in, file);
      // The last entry registered runs first: the file goes, then the private folder.
      dir.toFile().deleteOnExit();
      file.toFile().deleteOnExit();
      return tryPath(file, faults);
    } catch (IOException e) {
      faults.add("jar resource " + resource + ": " + e.getMessage());
      return null;
    }
  }
}
