using System.Runtime.InteropServices;

namespace RiceMath.ChemProps;

internal static partial class Native
{
    static Native() => NativeLoader.Install();
}

/// <summary>Chemical property functions that call the C library.</summary>
public static partial class ChemProps
{
    /// <summary>Gets the version of the C library.</summary>
    /// <returns>The version text.</returns>
    public static string Version() => Marshal.PtrToStringUTF8(Native.rm_chemprops_version()) ?? string.Empty;

    private static void Check(int status, in NativeDetail detail)
    {
        if (status != 0)
        {
            throw ChempropsException.From(status, in detail);
        }
    }

    private static void RequireLength(int actual, int expected, string name)
    {
        if (actual != expected)
        {
            throw new ArgumentException($"{name} needs {expected} numbers, got {actual}", name);
        }
    }
}
