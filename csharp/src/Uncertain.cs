using System.Globalization;
using System.Runtime.InteropServices;

namespace RiceMath.ChemProps;

/// <summary>The C struct rm_measured_out.</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct NativeOut
{
    public double Value;
    public double StdDev;
    public int Note;
}

/// <summary>One measured number: a nominal value and its standard deviation.</summary>
public readonly record struct Measured
{
    /// <summary>Creates a measured number.</summary>
    /// <param name="value">The nominal value.</param>
    /// <param name="stdDev">The standard deviation, finite and not negative; 0 is an exact input.</param>
    /// <exception cref="ChempropsException">The standard deviation is negative, infinite or NaN.</exception>
    public Measured(double value, double stdDev)
    {
        if (!double.IsFinite(stdDev) || stdDev < 0.0)
        {
            throw new ChempropsException(ChempropsErrorKind.InvalidInput, -1, "std_dev", "must be finite and not negative");
        }

        Value = value;
        StdDev = stdDev;
    }

    /// <summary>Gets the nominal value.</summary>
    public double Value { get; }

    /// <summary>Gets the standard deviation, in the unit of the value.</summary>
    public double StdDev { get; }

    /// <summary>Makes an exact input: the standard deviation is 0.</summary>
    /// <param name="value">The exact value.</param>
    /// <returns>The measured number.</returns>
    public static Measured Exact(double value) => new(value, 0.0);
}

/// <summary>The result of an uncertain call: value, standard deviation, gradient and warnings.</summary>
public sealed record Propagated
{
    private readonly double value;
    private readonly double stdDev;
    private readonly ChempropsException? unavailable;

    internal Propagated(double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, ChempropsException? unavailable)
    {
        this.value = value;
        this.stdDev = stdDev;
        Gradient = gradient;
        Warnings = warnings;
        this.unavailable = unavailable;
    }

    /// <summary>Gets the partial derivatives of the output for each input, in the order of the plain method.</summary>
    public IReadOnlyList<double> Gradient { get; }

    /// <summary>Gets the warnings, for example <c>near_limit: t</c>; empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Gets a value that tells whether the output is available.</summary>
    public bool IsAvailable => unavailable is null;

    /// <summary>Gets the nominal value; it equals the value of the plain call.</summary>
    /// <exception cref="ChempropsException">The output is unavailable; the exception holds the reason.</exception>
    public double Value => unavailable is null ? value : throw unavailable;

    /// <summary>Gets the standard deviation, in the unit of the value.</summary>
    /// <exception cref="ChempropsException">The output is unavailable; the exception holds the reason.</exception>
    public double StdDev => unavailable is null ? stdDev : throw unavailable;

    /// <inheritdoc />
    public override string ToString()
    {
        var head = unavailable is null
            ? string.Create(CultureInfo.InvariantCulture, $"{value:R} +/- {stdDev:R}")
            : "unavailable: " + unavailable.Reason;
        var text = head + " gradient [" + string.Join(", ", Gradient.Select(g => g.ToString("R", CultureInfo.InvariantCulture))) + "]";
        return Warnings.Count == 0 ? text : text + " warnings [" + string.Join("; ", Warnings) + "]";
    }
}

/// <summary>Helpers of the generated uncertainty methods.</summary>
internal static class Uncertain
{
    private const int NearLimit = 1;
    private const int Unavailable = 2;

    internal static ReadOnlySpan<double> Check(int n, ReadOnlySpan<double> x, ReadOnlySpan<double> u, ReadOnlySpan<double> r)
    {
        if (x.Length != n)
        {
            throw new ArgumentException($"x needs {n} numbers, got {x.Length}", nameof(x));
        }

        if (u.Length != n)
        {
            throw new ArgumentException($"u needs {n} numbers, got {u.Length}", nameof(u));
        }

        if (r.Length == 0)
        {
            return default;
        }

        if (r.Length != n * n)
        {
            throw new ArgumentException($"r needs {n * n} numbers or none, got {r.Length}", nameof(r));
        }

        return r;
    }

    internal static double[] Gradient(int n)
    {
        var g = new double[n];
        Array.Fill(g, double.NaN);
        return g;
    }

    internal static Propagated Finish(int status, in NativeOut output, double[] gradient, in NativeDetail detail, string[] names)
    {
        if (status != 0)
        {
            var error = ChempropsException.From(status, in detail);
            if (error.Kind == ChempropsErrorKind.NoValue)
            {
                return new Propagated(double.NaN, double.NaN, gradient, [], error);
            }

            throw error;
        }

        if ((output.Note & 0xFF) == Unavailable)
        {
            return new Propagated(double.NaN, double.NaN, gradient, [], ChempropsException.From(ChempropsErrorKind.NoValue, in detail));
        }

        IReadOnlyList<string> warnings = [];
        if ((output.Note & 0xFF) == NearLimit)
        {
            var at = (output.Note >> 8) - 1;
            warnings = ["near_limit" + (at >= 0 && at < names.Length ? ": " + names[at] : string.Empty)];
        }

        return new Propagated(output.Value, output.StdDev, gradient, warnings, null);
    }
}
