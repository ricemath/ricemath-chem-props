using System.Runtime.CompilerServices;
using System.Text;

namespace RiceMath.ChemProps;

[InlineArray(32)]
internal struct FieldText
{
    private byte element;
}

[InlineArray(128)]
internal struct ReasonText
{
    private byte element;
}

[InlineArray(8)]
internal struct CoefficientArray
{
    private double element;
}

/// <summary>The C struct RmChempropsErrorDetail.</summary>
internal struct NativeDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public FieldText Field;
    public ReasonText Reason;

    public static string Text(ReadOnlySpan<byte> bytes)
    {
        var end = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? bytes : bytes[..end]);
    }
}

/// <summary>The C struct RmChempropsRecord.</summary>
internal struct NativeRecord
{
    public int Present;
    public int Form;
    public ulong Count;
    public double Tmin;
    public double Tmax;
    public CoefficientArray Coefficients;
}
