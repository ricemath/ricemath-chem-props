namespace RiceMath.ChemProps;

/// <summary>The kind of an error of the C library.</summary>
public enum ChempropsErrorKind
{
    /// <summary>An input is not valid.</summary>
    InvalidInput = 1,

    /// <summary>The inputs are valid but the result does not exist.</summary>
    NoValue = 2,

    /// <summary>A required pointer was null.</summary>
    NullPointer = 3,

    /// <summary>The library caught an internal panic.</summary>
    Panic = 4,

    /// <summary>The library gave an error that this binding does not know.</summary>
    UnknownError = 5,
}

/// <summary>The one exception of the library. It carries the error detail of the C library.</summary>
public sealed class ChempropsException : Exception
{
    private const uint HasExpected = 1;
    private const uint HasFound = 2;
    private const uint HasIndex = 4;
    private const uint HasExpectedValue = 8;
    private const uint HasFoundValue = 16;

    internal ChempropsException(int status, in NativeDetail detail)
    {
        var raw = status & 0xFF;
        Kind = raw is >= 1 and <= 5 ? (ChempropsErrorKind)raw : ChempropsErrorKind.UnknownError;
        Position = (status >> 8) - 1;
        Field = NativeDetail.Text(detail.Field);
        Reason = NativeDetail.Text(detail.Reason);
        Expected = (detail.Set & HasExpected) != 0 ? detail.Expected : null;
        Found = (detail.Set & HasFound) != 0 ? detail.Found : null;
        Index = (detail.Set & HasIndex) != 0 ? detail.Index : null;
        ExpectedValue = (detail.Set & HasExpectedValue) != 0 ? detail.ExpectedValue : null;
        FoundValue = (detail.Set & HasFoundValue) != 0 ? detail.FoundValue : null;
        Description = Describe(Kind, Position, Field, Reason);
    }

    internal ChempropsException(ChempropsErrorKind kind, int position, string field, string reason)
    {
        Kind = kind;
        Position = position;
        Field = field;
        Reason = reason;
        Description = Describe(kind, position, field, reason);
    }

    /// <summary>Gets the error kind.</summary>
    public ChempropsErrorKind Kind { get; }

    /// <summary>Gets the position of the failing parameter (from 0), or -1 when none is named.</summary>
    public int Position { get; }

    /// <summary>Gets the name of the failing field, or an empty text.</summary>
    public string Field { get; }

    /// <summary>Gets the reason text, or an empty text.</summary>
    public string Reason { get; }

    /// <summary>Gets the expected integer, when the library sets it.</summary>
    public ulong? Expected { get; }

    /// <summary>Gets the found integer, when the library sets it.</summary>
    public ulong? Found { get; }

    /// <summary>Gets the index, when the library sets it.</summary>
    public ulong? Index { get; }

    /// <summary>Gets the expected real value, when the library sets it.</summary>
    public double? ExpectedValue { get; }

    /// <summary>Gets the found real value, when the library sets it.</summary>
    public double? FoundValue { get; }

    /// <inheritdoc />
    public override string Message => Description;

    private string Description { get; }

    internal static ChempropsException From(int status, in NativeDetail detail) => new(status, in detail);

    internal static ChempropsException From(ChempropsErrorKind kind, in NativeDetail detail) =>
        new(kind, -1, NativeDetail.Text(detail.Field), NativeDetail.Text(detail.Reason));

    private static string Describe(ChempropsErrorKind kind, int position, string field, string reason)
    {
        var text = new System.Text.StringBuilder(kind.ToString());
        if (field.Length > 0)
        {
            text.Append(": field ").Append(field);
        }

        if (position >= 0)
        {
            text.Append(" (parameter ").Append(position).Append(')');
        }

        if (reason.Length > 0)
        {
            text.Append(": ").Append(reason);
        }

        return text.ToString();
    }
}
