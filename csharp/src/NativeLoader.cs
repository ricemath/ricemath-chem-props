using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.ChemProps;

/// <summary>Finds and loads the C library once.</summary>
internal static class NativeLoader
{
    internal const string Variable = "RICEMATH_CHEM_PROPS_LIB";
    internal const string LibraryName = "ricemath_chem_props_capi";

    private static readonly object Gate = new();
    private static bool installed;

    internal static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return LibraryName + ".dll";
        }

        return OperatingSystem.IsMacOS() ? "lib" + LibraryName + ".dylib" : "lib" + LibraryName + ".so";
    }

    internal static void Install()
    {
        lock (Gate)
        {
            if (installed)
            {
                return;
            }

            NativeLibrary.SetDllImportResolver(typeof(NativeLoader).Assembly, Resolve);
            installed = true;
        }
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != LibraryName)
        {
            return IntPtr.Zero;
        }

        var environment = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(environment) && NativeLibrary.TryLoad(environment, out var fromVariable))
        {
            return fromVariable;
        }

        var packaged = Path.Combine(
            AppContext.BaseDirectory,
            "runtimes",
            RuntimeInformation.RuntimeIdentifier,
            "native",
            FileName());
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out var fromPackage))
        {
            return fromPackage;
        }

        if (NativeLibrary.TryLoad(FileName(), assembly, path, out var fromSystem))
        {
            return fromSystem;
        }

        var detail = string.IsNullOrEmpty(environment) ? string.Empty : $" (the value '{environment}' did not load)";
        throw new DllNotFoundException(
            $"The C library was not found. Set the environment variable {Variable} to the full path of "
            + $"{FileName()}{detail}, or put {FileName()} where the system finds it.");
    }
}
