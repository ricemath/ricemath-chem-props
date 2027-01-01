package com.ricemath.chemprops;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.concurrent.ConcurrentHashMap;

/** Calls of the C functions. Each call uses its own confined arena. */
@SuppressWarnings("restricted")
final class Native {
  private static final Linker LINKER = loadLinker();
  private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
  private static final int DETAIL_SIZE = 208;
  private static final int RECORD_SIZE = 96;

  /** What the output pointer of a function holds. */
  enum Out {
    F64,
    F32,
    I32,
    RECORD
  }

  private Native() {}

  private static Linker loadLinker() {
    Library.lookup();
    try {
      return Linker.nativeLinker();
    } catch (UnsupportedOperationException e) {
      UnsatisfiedLinkError error =
          new UnsatisfiedLinkError(
              "cannot link the chemprops C library "
                  + Library.fileName()
                  + " for the platform "
                  + Library.platform()
                  + ". Set the system property "
                  + Library.PROPERTY
                  + " to a library supported by a JVM with a native linker for this platform.");
      error.initCause(e);
      throw error;
    }
  }

  private static final System.Logger LOG = System.getLogger("com.ricemath.chemprops");

  /** Calls a C function ending in _propagate; r may be null for independent inputs. */
  static Propagated propagate(
      String function, String[] names, ChempropsRecord record, double[] x, double[] u, double[] r) {
    int n = names.length;
    checkLength(x, n, "x");
    checkLength(u, n, "u");
    if (r != null) {
      checkLength(r, n * n, "r");
    }
    List<MemoryLayout> layouts = new ArrayList<>();
    if (record != null) {
      layouts.add(ValueLayout.ADDRESS);
    }
    for (int i = 0; i < 6; i++) {
      layouts.add(ValueLayout.ADDRESS);
    }
    MethodHandle handle =
        HANDLES.computeIfAbsent(
            function,
            name ->
                LINKER.downcallHandle(
                    Library.lookup()
                        .find(name)
                        .orElseThrow(() -> new UnsatisfiedLinkError("symbol " + name + " is missing")),
                    FunctionDescriptor.of(
                        ValueLayout.JAVA_INT, layouts.toArray(new MemoryLayout[0]))));
    try (Arena arena = Arena.ofConfined()) {
      List<Object> values = new ArrayList<>();
      if (record != null) {
        values.add(writeRecord(arena, record));
      }
      values.add(arena.allocateFrom(ValueLayout.JAVA_DOUBLE, x));
      values.add(arena.allocateFrom(ValueLayout.JAVA_DOUBLE, u));
      values.add(r == null ? MemorySegment.NULL : arena.allocateFrom(ValueLayout.JAVA_DOUBLE, r));
      MemorySegment output = arena.allocate(24, 8);
      MemorySegment gradient = arena.allocate(8L * n, 8);
      for (int i = 0; i < n; i++) {
        gradient.setAtIndex(ValueLayout.JAVA_DOUBLE, i, Double.NaN);
      }
      MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);
      values.add(output);
      values.add(gradient);
      values.add(detail);
      int code;
      try {
        code = (int) handle.invokeWithArguments(values);
      } catch (RuntimeException | Error e) {
        throw e;
      } catch (Throwable e) {
        throw new IllegalStateException("native call failed: " + function, e);
      }
      double[] g = gradient.toArray(ValueLayout.JAVA_DOUBLE);
      if (code != 0) {
        ChempropsException e = error(code, detail);
        if (e.kind() == ChempropsException.Kind.NO_VALUE) {
          return new Propagated(Double.NaN, Double.NaN, g, List.of(), e);
        }
        throw e;
      }
      int note = output.get(ValueLayout.JAVA_INT, 16);
      List<String> warnings = List.of();
      if ((note & 0xFF) == 1) {
        int at = (note >> 8) - 1;
        String text = "near_limit" + (at >= 0 && at < n ? ": " + names[at] : "");
        warnings = List.of(text);
        LOG.log(System.Logger.Level.WARNING, "{0}: {1}", function, text);
      }
      return new Propagated(
          output.get(ValueLayout.JAVA_DOUBLE, 0),
          output.get(ValueLayout.JAVA_DOUBLE, 8),
          g,
          warnings,
          null);
    }
  }

  private static void checkLength(double[] a, int length, String name) {
    java.util.Objects.requireNonNull(a, name);
    if (a.length != length) {
      throw new IllegalArgumentException(name + " needs " + length + " numbers, got " + a.length);
    }
  }

  static double f64(String function, Object... args) {
    return (Double) call(function, Out.F64, args);
  }

  static float f32(String function, Object... args) {
    return (Float) call(function, Out.F32, args);
  }

  static String versionText() {
    MemorySegment symbol =
        Library.lookup()
            .find("rm_chemprops_version")
            .orElseThrow(() -> new UnsatisfiedLinkError("symbol rm_chemprops_version is missing"));
    MethodHandle handle =
        LINKER.downcallHandle(symbol, FunctionDescriptor.of(ValueLayout.ADDRESS));
    try {
      MemorySegment text = (MemorySegment) handle.invokeExact();
      return text.reinterpret(256).getString(0);
    } catch (RuntimeException | Error e) {
      throw e;
    } catch (Throwable e) {
      throw new IllegalStateException("native call failed: rm_chemprops_version", e);
    }
  }

  private static MethodHandle handle(String function, Out out, Object[] args) {
    return HANDLES.computeIfAbsent(
        function,
        name -> {
          List<MemoryLayout> layouts = new ArrayList<>();
          for (Object arg : args) {
            layouts.add(layoutOf(arg));
          }
          layouts.add(ValueLayout.ADDRESS);
          layouts.add(ValueLayout.ADDRESS);
          FunctionDescriptor descriptor =
              FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts.toArray(new MemoryLayout[0]));
          MemorySegment symbol =
              Library.lookup()
                  .find(name)
                  .orElseThrow(() -> new UnsatisfiedLinkError("symbol " + name + " is missing"));
          return LINKER.downcallHandle(symbol, descriptor);
        });
  }

  private static MemoryLayout layoutOf(Object arg) {
    return switch (arg) {
      case Double d -> ValueLayout.JAVA_DOUBLE;
      case Float f -> ValueLayout.JAVA_FLOAT;
      case Long l -> ValueLayout.JAVA_LONG;
      default -> ValueLayout.ADDRESS;
    };
  }

  static Object call(String function, Out out, Object... args) {
    MethodHandle handle = handle(function, out, args);
    try (Arena arena = Arena.ofConfined()) {
      List<Object> values = new ArrayList<>();
      for (Object arg : args) {
        values.add(convert(arena, arg));
      }
      MemorySegment output =
          switch (out) {
            case F64 -> arena.allocate(ValueLayout.JAVA_DOUBLE);
            case F32 -> arena.allocate(ValueLayout.JAVA_FLOAT);
            case I32 -> arena.allocate(ValueLayout.JAVA_INT);
            case RECORD -> arena.allocate(RECORD_SIZE, 8);
          };
      MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);
      values.add(output);
      values.add(detail);
      int code;
      try {
        code = (int) handle.invokeWithArguments(values);
      } catch (RuntimeException | Error e) {
        throw e;
      } catch (Throwable e) {
        throw new IllegalStateException("native call failed: " + function, e);
      }
      if (code != 0) {
        throw error(code, detail);
      }
      return switch (out) {
        case F64 -> output.get(ValueLayout.JAVA_DOUBLE, 0);
        case F32 -> output.get(ValueLayout.JAVA_FLOAT, 0);
        case I32 -> output.get(ValueLayout.JAVA_INT, 0);
        case RECORD -> readRecord(output);
      };
    }
  }

  private static Object convert(Arena arena, Object arg) {
    return switch (arg) {
      case Double d -> d;
      case Float f -> f;
      case Long l -> l;
      case double[] a -> arena.allocateFrom(ValueLayout.JAVA_DOUBLE, a);
      case float[] a -> arena.allocateFrom(ValueLayout.JAVA_FLOAT, a);
      case byte[] a -> arena.allocateFrom(ValueLayout.JAVA_BYTE, a);
      case ChempropsRecord r -> writeRecord(arena, r);
      default -> throw new IllegalArgumentException("unsupported argument " + arg);
    };
  }

  private static MemorySegment writeRecord(Arena arena, ChempropsRecord r) {
    MemorySegment s = arena.allocate(RECORD_SIZE, 8);
    s.set(ValueLayout.JAVA_INT, 0, 1);
    s.set(ValueLayout.JAVA_INT, 4, r.form());
    s.set(ValueLayout.JAVA_LONG, 8, r.count());
    s.set(ValueLayout.JAVA_DOUBLE, 16, r.tmin());
    s.set(ValueLayout.JAVA_DOUBLE, 24, r.tmax());
    double[] c = r.coefficients();
    for (int i = 0; i < 8; i++) {
      s.set(ValueLayout.JAVA_DOUBLE, 32L + 8L * i, c[i]);
    }
    return s;
  }

  private static Optional<ChempropsRecord> readRecord(MemorySegment s) {
    if (s.get(ValueLayout.JAVA_INT, 0) == 0) {
      return Optional.empty();
    }
    double[] c = new double[8];
    for (int i = 0; i < 8; i++) {
      c[i] = s.get(ValueLayout.JAVA_DOUBLE, 32L + 8L * i);
    }
    return Optional.of(
        new ChempropsRecord(
            s.get(ValueLayout.JAVA_INT, 4),
            s.get(ValueLayout.JAVA_LONG, 8),
            s.get(ValueLayout.JAVA_DOUBLE, 16),
            s.get(ValueLayout.JAVA_DOUBLE, 24),
            c));
  }

  private static ChempropsException error(int code, MemorySegment d) {
    ChempropsException.Kind kind =
        switch (code & 0xFF) {
          case 1 -> ChempropsException.Kind.INVALID_INPUT;
          case 2 -> ChempropsException.Kind.NO_VALUE;
          case 3 -> ChempropsException.Kind.NULL_POINTER;
          case 4 -> ChempropsException.Kind.PANIC;
          default -> ChempropsException.Kind.UNKNOWN_ERROR;
        };
    int position = (code >> 8) - 1;
    return new ChempropsException(
        kind,
        position,
        d.asSlice(48, 32).getString(0),
        d.asSlice(80, 128).getString(0),
        d.get(ValueLayout.JAVA_INT, 4),
        d.get(ValueLayout.JAVA_LONG, 8),
        d.get(ValueLayout.JAVA_LONG, 16),
        d.get(ValueLayout.JAVA_LONG, 24),
        d.get(ValueLayout.JAVA_DOUBLE, 32),
        d.get(ValueLayout.JAVA_DOUBLE, 40));
  }
}
