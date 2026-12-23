namespace RiceMath.ChemProps;

/// <summary>One parsed line: the form, the valid range in K and the coefficients.</summary>
/// <param name="Form">The number of the equation form.</param>
/// <param name="Count">How many coefficients are set.</param>
/// <param name="Tmin">The lowest valid temperature in K.</param>
/// <param name="Tmax">The highest valid temperature in K.</param>
/// <param name="Coefficients">The eight coefficient slots; unused slots are zero.</param>
public readonly record struct ChempropsRecord(
    int Form,
    long Count,
    double Tmin,
    double Tmax,
    IReadOnlyList<double> Coefficients)
{
    internal static ChempropsRecord? FromNative(in NativeRecord native)
    {
        if (native.Present == 0)
        {
            return null;
        }

        var values = new double[8];
        for (var i = 0; i < values.Length; i++)
        {
            values[i] = native.Coefficients[i];
        }

        return new ChempropsRecord(native.Form, (long)native.Count, native.Tmin, native.Tmax, values);
    }

    internal NativeRecord ToNative()
    {
        var native = new NativeRecord
        {
            Present = 1,
            Form = Form,
            Count = (ulong)Count,
            Tmin = Tmin,
            Tmax = Tmax,
        };
        for (var i = 0; i < 8 && i < Coefficients.Count; i++)
        {
            native.Coefficients[i] = Coefficients[i];
        }

        return native;
    }
}
