using RiceMath.ChemProps.Tests;

var fx = new Fixtures();
var failed = 0;
foreach (var (name, run) in new (string, Func<int>)[]
{
    ("replay", () => ReplayTests.Main(fx)),
    ("coverage", () => OtherTests.Coverage(fx)),
    ("errors", OtherTests.Errors),
    ("threads", () => OtherTests.Threads(fx)),
    ("page", () => OtherTests.Page(fx)),
})
{
    var n = run();
    Console.WriteLine($"{name}: {(n == 0 ? "ok" : "FAILED " + n)}");
    failed += n;
}

return failed == 0 ? 0 : 1;
