Imports RiceMath.ChemProps

Module Program
    Sub Main()
        Dim pressure As Double = ChemProps.AntoinePressure(4.5, 1500.0, -60.0, 300.0)
        Console.WriteLine(pressure.ToString("0.000000", System.Globalization.CultureInfo.InvariantCulture))
        Try
            ChemProps.AntoinePressure(Double.NaN, 1500.0, -60.0, 300.0)
        Catch e As ChempropsException
            Console.WriteLine($"{e.Kind} field={e.Field} position={e.Position}")
        End Try
        Dim result As Propagated = ChemProps.AntoinePressure(
            New Measured(4.5, 0.01), New Measured(1500.0, 5.0), Measured.Exact(-60.0), New Measured(300.0, 0.5))
        Console.WriteLine($"{result.Value.ToString("0.000000", System.Globalization.CultureInfo.InvariantCulture)} +/- {result.StdDev.ToString("0.000000", System.Globalization.CultureInfo.InvariantCulture)}")
    End Sub
End Module
