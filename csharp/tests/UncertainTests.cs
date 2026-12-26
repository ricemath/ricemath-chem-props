using System.Globalization;

namespace RiceMath.ChemProps.Tests;

internal delegate Propagated PropagateFunction(ReadOnlySpan<double> x, ReadOnlySpan<double> u, ReadOnlySpan<double> r);

internal delegate Propagated RecordPropagateFunction(ChempropsRecord record, ReadOnlySpan<double> x, ReadOnlySpan<double> u, ReadOnlySpan<double> r);

/// <summary>Tests of the Measured overloads and the Propagate methods.</summary>
internal static class UncertainTests
{
    // The invented records of tests/uncertain_chem.rs: the form name, then the text after "example;;;p;<form>;".
    private static readonly Dictionary<string, string> Records = new()
    {
        ["antoine"] = "250;450;5.0 1200.0 -40.0",
        ["wagner25"] = "250;560;-7.5 1.6 -2.5 -3.0 560 4.5e6",
        ["wagner36"] = "250;560;-7.5 1.6 -2.5 -3.0 560 4.5e6",
        ["dippr100"] = "200;800;2 0.5 1e-3 1e-6 1e-9",
        ["dippr101"] = "200;800;20 -2000 -1.5 1e-5 2",
        ["dippr102"] = "200;800;1e-6 0.8 100 1000",
        ["dippr104"] = "200;800;0.1 -50 1e6 -1e18 1e20",
        ["dippr105"] = "200;600;100 0.25 600 0.28",
        ["dippr106"] = "200;500;5e4 0.38 0.1 -0.05 0.02 500",
        ["dippr107"] = "200;800;29000 90000 2000 60000 900",
        ["nasa7"] = "200;1000;3.5 1e-3 -2e-7 1e-10 -1e-14 0 0",
        ["shomate"] = "200;1000;25 50 -20 5 0.1 0 0 0",
    };

    private static ChempropsRecord Record(string form) =>
        ChemProps.ParseRecord($"example;;;p;{form};{Records[form]}") ?? throw new InvalidOperationException("no record " + form);

    private static string Pascal(string s) => OtherTests.Pascal(s);

    private static bool Close(double got, double want) =>
        Math.Abs(got - want) <= 1e-9 * Math.Max(Math.Abs(want), 1e-300);

    /// <summary>Given the reference table, when the overloads and Propagate methods run, then value and gradient agree.</summary>
    internal static int Replay(Fixtures fx)
    {
        var failures = 0;
        var rows = 0;
        foreach (var row in File.ReadLines(Path.Combine(fx.Root, "tests/data/uncertain_reference.tsv"))
            .Where(l => l.Length > 0 && !l.StartsWith('#')).Select(l => l.Split('\t')))
        {
            var n = int.Parse(row[1], CultureInfo.InvariantCulture);
            var x = row[2..(2 + n)].Select(Fixtures.Number).ToArray();
            var want = Fixtures.Number(row[2 + n]);
            var wantGradient = row[(3 + n)..(3 + 2 * n)].Select(Fixtures.Number).ToArray();
            var zero = new double[n];
            var isU = row[0].EndsWith("_u", StringComparison.Ordinal);
            var name = row[0][..row[0].LastIndexOf('_')];
            Propagated result;
            if (name.StartsWith("record_eval_", StringComparison.Ordinal))
            {
                var record = Record(name["record_eval_".Length..]);
                result = isU
                    ? ChemProps.RecordEval(record, new Measured(x[0], 0.0))
                    : ChemProps.RecordEvalPropagate(record, x, zero);
            }
            else
            {
                var pascal = Pascal(name);
                if (isU)
                {
                    var method = typeof(ChemProps).GetMethods()
                        .Single(m => m.Name == pascal && m.GetParameters().Length == n && m.GetParameters().All(p => p.ParameterType == typeof(Measured)));
                    result = (Propagated)method.Invoke(null, x.Select(v => (object)new Measured(v, 0.0)).ToArray())!;
                }
                else
                {
                    var method = typeof(ChemProps).GetMethod(pascal + "Propagate")!;
                    result = method.CreateDelegate<PropagateFunction>()(x, zero, default);
                }
            }

            rows++;
            var bad = !Close(result.Value, want) || result.StdDev != 0.0 || result.Warnings.Count != 0;
            for (var k = 0; k < n; k++)
            {
                bad |= !Close(result.Gradient[k], wantGradient[k]);
            }

            if (bad)
            {
                Console.Error.WriteLine($"uncertain replay {row[0]} {string.Join(',', x)}: got {result}");
                failures++;
            }
        }

        Console.WriteLine($"uncertain replay: {rows} rows");
        return failures + (rows == 206 ? 0 : 1);
    }

    /// <summary>Given plain calls with double and float arguments, when they compile, then no overload is ambiguous and the bits are the same.</summary>
    internal static int Plain()
    {
        var failures = 0;
        var d = ChemProps.CgOmega(2.0);
        var f = ChemProps.CgOmega(2.0f);
        var a = ChemProps.AntoinePressure(4.5, 1500.0, -60.0, 300.0);
        var af = ChemProps.AntoinePressure(4.5f, 1500.0f, -60.0f, 300.0f);
        var m = ChemProps.CgOmega(Measured.Exact(2.0));
        var ma = ChemProps.AntoinePressure(Measured.Exact(4.5), Measured.Exact(1500.0), Measured.Exact(-60.0), Measured.Exact(300.0));
        failures += Expect(m.Value.Equals(d) && m.StdDev == 0.0, "exact CgOmega value has the bits of the plain call");
        failures += Expect(ma.Value.Equals(a) && ma.StdDev == 0.0, "exact AntoinePressure value has the bits of the plain call");
        failures += Expect(f > 0.0f && af > 0.0f, "float calls run");
        var spread = ChemProps.AntoinePressure(Measured.Exact(4.5), Measured.Exact(1500.0), Measured.Exact(-60.0), new Measured(300.0, 1.0));
        failures += Expect(spread.Value.Equals(a) && spread.StdDev > 0.0, "a measured input gives a standard deviation and the same value");
        return failures;
    }

    /// <summary>Given bad input, when an uncertain call runs, then the error, the warning or the unavailable output is as the rules say.</summary>
    internal static int Rules()
    {
        var failures = 0;
        foreach (var bad in new[] { -1.0, double.PositiveInfinity, double.NaN })
        {
            var e = Catch(() => new Measured(1.0, bad));
            failures += Expect(e is { Kind: ChempropsErrorKind.InvalidInput, Field: "std_dev" } && e.Message.Contains("std_dev", StringComparison.Ordinal), $"std_dev {bad} is an error that names std_dev");
        }

        var record = Record("antoine");
        var near = ChemProps.RecordEval(record, new Measured(449.0, 1.0));
        failures += Expect(near.Warnings.Count == 1 && near.Warnings[0] == "near_limit: t" && near.ToString().Contains("near_limit: t", StringComparison.Ordinal), "near_limit warning names the input: " + near);
        var quiet = ChemProps.RecordEval(record, new Measured(350.0, 1.0));
        failures += Expect(quiet.Warnings.Count == 0 && quiet.IsAvailable, "no warning inside the range");
        var outside = Catch(() => ChemProps.RecordEval(record, new Measured(500.0, 0.0)));
        failures += Expect(outside is not null, "a nominal value outside the range is an error");
        var jump = ChemProps.RecordEval(Record("dippr105"), new Measured(600.0, 1.0));
        var thrown = Catch(() => _ = jump.Value);
        failures += Expect(!jump.IsAvailable && thrown is { Kind: ChempropsErrorKind.NoValue } && thrown.Reason.Length > 0, "a jump gives an unavailable output with a reason");
        failures += Expect(Catch(() => _ = jump.StdDev) is not null && jump.ToString().StartsWith("unavailable", StringComparison.Ordinal), "StdDev of an unavailable output throws");
        var exact = ChemProps.RecordEval(Record("dippr105"), Measured.Exact(600.0));
        failures += Expect(exact.IsAvailable && exact.StdDev == 0.0, "an exact input gives std_dev 0: " + exact);
        var bad2 = Catch(() => ChemProps.RecordEvalPropagate(record, [300.0], [-1.0]));
        failures += Expect(bad2 is { Field: "std_dev" }, "Propagate refuses a negative std_dev");
        var shape = false;
        try
        {
            ChemProps.RecordEvalPropagate(record, [300.0], [1.0, 2.0]);
        }
        catch (ArgumentException)
        {
            shape = true;
        }

        failures += Expect(shape, "a span of the wrong length is refused");
        var linked = ChemProps.AcentricFactorPropagate([4.5e6, 5e5], [1e4, 1e3], [1.0, 0.5, 0.5, 1.0]);
        var free = ChemProps.AcentricFactorPropagate([4.5e6, 5e5], [1e4, 1e3]);
        var identity = ChemProps.AcentricFactorPropagate([4.5e6, 5e5], [1e4, 1e3], [1.0, 0.0, 0.0, 1.0]);
        var g = linked.Gradient;
        var sum = Math.Sqrt(Math.Pow(g[0] * 1e4, 2) + Math.Pow(g[1] * 1e3, 2) + (2 * g[0] * g[1] * 1e4 * 1e3 * 0.5));
        failures += Expect(Math.Abs(linked.StdDev - sum) <= 1e-9 * sum && free.StdDev.Equals(identity.StdDev), "correlation matrix follows the variance rule");
        return failures;
    }

    private static int Expect(bool ok, string what)
    {
        if (ok)
        {
            return 0;
        }

        Console.Error.WriteLine("uncertain test: " + what);
        return 1;
    }

    private static ChempropsException? Catch(Action action)
    {
        try
        {
            action();
        }
        catch (ChempropsException e)
        {
            return e;
        }

        return null;
    }

    internal static int All(Fixtures fx) => Plain() + Rules() + Replay(fx) + Page(fx);

    private static int Page(Fixtures fx)
    {
        var page = File.ReadAllText(Path.Combine(fx.Root, "csharp/README.md"));
        var match = System.Text.RegularExpressions.Regex.Match(page, @"<!-- expected output of the uncertain example -->\s*```text\n(.*?)```", System.Text.RegularExpressions.RegexOptions.Singleline);
        var got = Tests.Example.RunUncertain();
        if (match.Success && match.Groups[1].Value == got)
        {
            return 0;
        }

        Console.Error.WriteLine("page: uncertain example output differs; the program prints:\n" + got);
        return 1;
    }
}
