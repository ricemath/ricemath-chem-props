using System.Globalization;
using System.Text.RegularExpressions;

namespace RiceMath.ChemProps.Tests;

/// <summary>One parameter of a C function.</summary>
internal sealed record CParam(string Type, bool Pointer, string Name);

/// <summary>One C function of the header.</summary>
internal sealed record CFunction(string Name, List<CParam> Params);

/// <summary>The arguments of one fixture row, read in the order of the header.</summary>
internal sealed class Args(Dictionary<string, string> fields, double t, double[] extra)
{
    private int next;

    internal double D(string name)
    {
        if (name == "t")
        {
            return t;
        }

        return fields.TryGetValue(name, out var text) ? Fixtures.List(text)[0] : extra[next++];
    }

    internal float F(string name) => (float)D(name);

    internal double[] V(string name) => Fixtures.List(fields[name]);

    internal float[] VF(string name) => Array.ConvertAll(V(name), x => (float)x);
}

/// <summary>Reads the test files and the C header of the repository.</summary>
internal sealed class Fixtures
{
    internal Fixtures()
    {
        var dir = AppContext.BaseDirectory;
        while (!File.Exists(Path.Combine(dir, "Cargo.toml")) || !Directory.Exists(Path.Combine(dir, "csharp")))
        {
            dir = Path.GetDirectoryName(dir) ?? throw new InvalidOperationException("repository root not found");
        }

        Root = dir;
        foreach (var f in Table("cases.tsv"))
        {
            if (!Cases.TryGetValue(f[0], out var map))
            {
                Cases[f[0]] = map = new Dictionary<string, string>();
            }

            map[f[1]] = f[2];
        }

        foreach (var line in File.ReadAllLines(Path.Combine(Root, "tests/fixtures/records.tsv")))
        {
            if (!line.StartsWith('#') && !line.StartsWith("record\t", StringComparison.Ordinal))
            {
                var tab = line.IndexOf('\t');
                Records[line[..tab]] = line[(tab + 1)..];
            }
        }
    }

    internal string Root { get; }

    internal Dictionary<string, Dictionary<string, string>> Cases { get; } = [];

    internal Dictionary<string, string> Records { get; } = [];

    internal static double Number(string s) => s switch
    {
        "-" or "nan" => double.NaN,
        "inf" => double.PositiveInfinity,
        "-inf" => double.NegativeInfinity,
        _ => double.Parse(s, CultureInfo.InvariantCulture),
    };

    internal static double[] List(string? s) =>
        s is null or "-" ? [] : Array.ConvertAll(s.Split(','), Number);

    internal List<string[]> Table(string name)
    {
        var rows = new List<string[]>();
        var head = true;
        foreach (var line in File.ReadAllLines(Path.Combine(Root, "tests/fixtures", name)))
        {
            if (line.StartsWith('#') || line.Length == 0)
            {
                continue;
            }

            if (head)
            {
                head = false;
                continue;
            }

            rows.Add(line.Split('\t'));
        }

        return rows;
    }

    internal List<CFunction> Header()
    {
        var text = File.ReadAllText(Path.Combine(Root, "capi/include/ricemath_chemprops.h"));
        var result = new List<CFunction>();
        foreach (Match m in Regex.Matches(text, @"^(?:const char \*|int32_t )(rm_chemprops_\w+)\((.*?)\);", RegexOptions.Multiline))
        {
            if (m.Groups[1].Value.EndsWith("_ratio") || m.Groups[1].Value.EndsWith("_i64"))
            {
                // The exact-number forms of this language come with its own task.
                continue;
            }

            var ps = new List<CParam>();
            if (m.Groups[2].Value != "void")
            {
                foreach (var p in m.Groups[2].Value.Split(','))
                {
                    var pm = Regex.Match(p.Trim(), @"^(?:const )?(\w+)\s*(\*?)\s*(\w+)$");
                    ps.Add(new CParam(pm.Groups[1].Value, pm.Groups[2].Value.Length > 0, pm.Groups[3].Value));
                }
            }

            result.Add(new CFunction(m.Groups[1].Value, ps));
        }

        return result;
    }

    internal Args ArgsOf(string[] row) => new(Cases[row[1]], Number(row[2]), List(row[3]));
}
