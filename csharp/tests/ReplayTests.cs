using System.Globalization;

namespace RiceMath.ChemProps.Tests;

/// <summary>Given the repository test files, when each row is replayed through C#, then it agrees.</summary>
internal static class ReplayTests
{
    internal static double[] Run(Fixtures fx, string[] row, bool f32)
    {
        var key = row[0];
        if (key is "parse_record" or "record_eval")
        {
            var line = fx.Records[fx.Cases[row[1]]["record"]];
            var rec = (f32 ? ChemProps.ParseRecordF32(line) : ChemProps.ParseRecord(line)) ?? throw new InvalidOperationException("no record");
            if (key == "record_eval")
            {
                var t = Fixtures.Number(row[2]);
                return [f32 ? ChemProps.RecordEval(rec, (float)t) : ChemProps.RecordEval(rec, t)];
            }

            return [rec.Tmin, rec.Tmax, .. rec.Coefficients];
        }

        return [Dispatch.Call(key, f32, fx.ArgsOf(row))];
    }

    internal static List<string> Replay(Fixtures fx, string file, bool f32, int[] counts)
    {
        var eps = Math.ScaleB(1.0, f32 ? -23 : -52);
        var failures = new List<string>();
        foreach (var row in fx.Table(file))
        {
            counts[0]++;
            var at = $"{file} {row[0]} case {row[1]} t {row[2]} x {row[3]} i {row[4]}";
            ChempropsException? error = null;
            double[] values = [];
            try
            {
                values = Run(fx, row, f32);
            }
            catch (ChempropsException e)
            {
                error = e;
            }

            if (row[5] != "-")
            {
                counts[1]++;
                if (error is null)
                {
                    failures.Add($"{at}: expected error {row[5]}, got a value");
                }
                else if (row[5].StartsWith("InvalidInput:", StringComparison.Ordinal))
                {
                    if (error.Kind != ChempropsErrorKind.InvalidInput || error.Field != row[5]["InvalidInput:".Length..])
                    {
                        failures.Add($"{at}: expected {row[5]}, got {error.Message}");
                    }
                }
                else if (error.Kind != ChempropsErrorKind.NoValue)
                {
                    failures.Add($"{at}: expected NoValue, got {error.Message}");
                }

                continue;
            }

            if (error is not null)
            {
                failures.Add($"{at}: unexpected {error.Message}");
                continue;
            }

            var index = row[4] == "-" ? 0 : int.Parse(row[4], CultureInfo.InvariantCulture);
            var want = Fixtures.Number(row[6]);
            var bound = Fixtures.Number(row[8]) * eps * Fixtures.Number(row[7]);
            if (!(Math.Abs(values[index] - want) <= bound))
            {
                failures.Add($"{at}: got {values[index]} oracle {want} bound {bound}");
            }
        }

        return failures;
    }

    internal static int Main(Fixtures fx)
    {
        var c64 = new int[2];
        var c32 = new int[2];
        var failures = Replay(fx, "values.tsv", false, c64);
        failures.AddRange(Replay(fx, "values_f32.tsv", true, c32));
        Console.WriteLine($"replay f64 rows {c64[0]} error rows {c64[1]}; f32 rows {c32[0]} error rows {c32[1]}");
        if (c64[0] < 1000 || c32[0] < 1000 || c64[1] == 0)
        {
            failures.Add("too few rows replayed");
        }

        foreach (var f in failures.Take(20))
        {
            Console.Error.WriteLine(f);
        }

        return failures.Count;
    }
}
