using System.Text.RegularExpressions;

namespace RiceMath.ChemProps.Tests;

/// <summary>Coverage, error, thread and page tests.</summary>
internal static class OtherTests
{
    private static readonly string[] ExceptionList = ["rm_chemprops_error_kind", "rm_chemprops_error_kind_name", "rm_chemprops_note_text"];

    internal static string Pascal(string s) =>
        string.Concat(s.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    /// <summary>Given each header function, then it has a method or an entry that the page explains.</summary>
    internal static int Coverage(Fixtures fx)
    {
        var failures = 0;
        var page = File.ReadAllText(Path.Combine(fx.Root, "csharp/README.md"));
        var absent = Regex.Match(page, "^Not in this language: (.*)$", RegexOptions.Multiline).Groups[1].Value.Split(", ");
        var methods = typeof(ChemProps).GetMethods().Where(m => m.IsStatic && m.DeclaringType == typeof(ChemProps)).ToList();
        var count = 0;
        foreach (var f in fx.Header())
        {
            count++;
            var name = f.Name["rm_chemprops_".Length..];
            if (ExceptionList.Contains(f.Name))
            {
                if (!page.Contains(f.Name, StringComparison.Ordinal))
                {
                    Console.Error.WriteLine($"{f.Name}: in the exception list but not named in csharp/README.md");
                    failures++;
                }

                continue;
            }

            var f32 = name.EndsWith("_f32", StringComparison.Ordinal);
            var plain = f32 ? name[..^4] : name;
            var core = Pascal(plain);
            var found = methods.Any(m => m.Name == core && (!f32 || m.GetParameters().Any(p => p.ParameterType.ToString().Contains("Single", StringComparison.Ordinal))))
                || (f32 && methods.Any(m => m.Name == core + "F32"));
            if (found == absent.Contains(plain))
            {
                Console.Error.WriteLine($"{f.Name}: it needs a C# method or an entry in the page, and not both");
                failures++;
            }
        }

        Console.WriteLine($"coverage: {count} header functions checked");
        return failures + (count > 100 ? 0 : 1);
    }

    /// <summary>Given input that the library rejects, when a method runs, then the exception names kind and fields.</summary>
    internal static int Errors()
    {
        var failures = 0;
        void Check(bool ok, string what)
        {
            if (!ok)
            {
                Console.Error.WriteLine("error test: " + what);
                failures++;
            }
        }

        var e = Catch(() => ChemProps.AntoinePressure(double.NaN, 1500.0, -60.0, 300.0));
        Check(e is { Kind: ChempropsErrorKind.InvalidInput, Field: "a", Position: 0 }, "f64 detail " + e?.Message);
        Check(e is not null && e.Reason.Length > 0 && e.Message.Contains("InvalidInput", StringComparison.Ordinal), "message");
        var g = Catch(() => ChemProps.AntoinePressure(4.5f, 1500.0f, -60.0f, float.NaN));
        Check(g is { Field: "t", Position: 3 }, "f32 detail " + g?.Message);
        var p = Catch(() => ChemProps.ParseRecord("only;three;fields"));
        Check(p is { Kind: ChempropsErrorKind.InvalidInput }, "parse " + p?.Message);
        Check(ChemProps.ParseRecord("# a comment") is null, "comment line");
        Check(ChemProps.AntoinePressure(4.5, 1500.0, -60.0, 300.0) > 0, "the process goes on after an error");
        var len = false;
        try
        {
            ChemProps.Dippr100(new double[3], 300.0);
        }
        catch (ArgumentException)
        {
            len = true;
        }

        Check(len, "a slice of the wrong length is refused");
        Check(ChemProps.Version().Length > 0, "version");
        return failures;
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

    /// <summary>Given 4 threads, when each replays the same rows, then every result is the same.</summary>
    internal static int Threads(Fixtures fx)
    {
        var rows = fx.Table("values.tsv").Where(r => r[5] == "-" && r[0] is not ("parse_record" or "record_eval")).Take(400).ToList();
        var expected = rows.Select(r => ReplayTests.Run(fx, r, false)[0]).ToList();
        var bad = 0;
        var threads = Enumerable.Range(0, 4).Select(_ => new Thread(() =>
        {
            for (var round = 0; round < 20; round++)
            {
                for (var i = 0; i < rows.Count; i++)
                {
                    if (!ReplayTests.Run(fx, rows[i], false)[0].Equals(expected[i]))
                    {
                        Interlocked.Increment(ref bad);
                    }
                }
            }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Console.WriteLine($"threads: 4 x 20 x {rows.Count} calls, {bad} differences");
        return bad;
    }

    /// <summary>Given csharp/README.md, then it has the example output, an error example and every function.</summary>
    internal static int Page(Fixtures fx)
    {
        var failures = 0;
        var page = File.ReadAllText(Path.Combine(fx.Root, "csharp/README.md"));
        foreach (var f in fx.Header())
        {
            var name = f.Name["rm_chemprops_".Length..];
            if (name.EndsWith("_f32", StringComparison.Ordinal) || name == "version" || typeof(ChemProps).GetMember(Pascal(name)).Length == 0)
            {
                continue;
            }

            if (!page.Contains("### " + Pascal(name), StringComparison.Ordinal))
            {
                Console.Error.WriteLine("page: no section for " + Pascal(name));
                failures++;
            }
        }

        var match = Regex.Match(page, @"<!-- expected output of the example -->\s*```text\n(.*?)```", RegexOptions.Singleline);
        var got = Example.Run();
        if (!match.Success || match.Groups[1].Value != got)
        {
            Console.Error.WriteLine("page: example output differs; the program prints:\n" + got);
            failures++;
        }

        var error = Regex.Match(page, @"<!-- expected output of the error example -->\s*```text\n(.*?)```", RegexOptions.Singleline);
        if (!error.Success || error.Groups[1].Value != Example.RunError())
        {
            Console.Error.WriteLine("page: error example output differs; the program prints:\n" + Example.RunError());
            failures++;
        }

        return failures;
    }
}
