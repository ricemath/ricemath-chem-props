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

    internal static string RunUncertain()
    {
        var writer = new StringWriter(CultureInfo.InvariantCulture);
        var plain = ChemProps.AntoinePressure(4.5, 1500.0, -60.0, 300.0);
        writer.WriteLine($"{plain:0.000000}");
        var result = ChemProps.AntoinePressure(
            new Measured(4.5, 0.01),
            new Measured(1500.0, 5.0),
            Measured.Exact(-60.0),
            new Measured(300.0, 0.5));
        writer.WriteLine($"{result.Value:0.000000} +/- {result.StdDev:0.000000}");
        var near = ChemProps.RecordEval(ChemProps.ParseRecord("example;;;p;antoine;250;450;5.0 1200.0 -40.0")!.Value, new Measured(449.0, 1.0));
        writer.WriteLine(string.Join(", ", near.Warnings));
        return writer.ToString();
    }
}
