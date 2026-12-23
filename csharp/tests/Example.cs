using System.Globalization;
using RiceMath.ChemProps;

namespace RiceMath.ChemProps.Tests;

/// <summary>The programs of csharp/README.md.</summary>
internal static class Example
{
    internal static string Run()
    {
        var writer = new StringWriter(CultureInfo.InvariantCulture);
        var antoine = ChemProps.AntoinePressure(4.5, 1500.0, -60.0, 300.0);
        writer.WriteLine($"{antoine:0.000000}");
        return writer.ToString();
    }

    internal static string RunError()
    {
        var writer = new StringWriter(CultureInfo.InvariantCulture);
        try
        {
            ChemProps.AntoinePressure(double.NaN, 1500.0, -60.0, 300.0);
        }
        catch (ChempropsException e)
        {
            writer.WriteLine($"{e.Kind} field={e.Field} position={e.Position}");
        }

        return writer.ToString();
    }
}
