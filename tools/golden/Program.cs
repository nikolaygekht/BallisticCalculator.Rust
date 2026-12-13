using System.Globalization;

// C# golden-data generator for the Rust port. Modes:
//   timespan <out-file>   TimeSpan.FromSeconds(x).TotalSeconds for the dt values of the hot loop
//                          (TrajectoryCalculator.cs: dt = TimeSpan.FromSeconds(step / vx).TotalSeconds)
// Output files are tab-separated, doubles as 16 hex digits of their bits.

switch (args.Length > 0 ? args[0] : "")
{
    case "timespan":
        TimeSpanProbe(args[1]);
        break;
    default:
        Console.Error.WriteLine("usage: timespan <out-file>");
        return 1;
}
return 0;

static string Bits(double v) => BitConverter.DoubleToInt64Bits(v).ToString("X16");

// Dumps TimeSpan.FromSeconds(x).TotalSeconds for x over the range the hot loop produces (a step of
// 1e-4…1 m over vx of 15…1500 m/s, i.e. ~1e-7…0.07 s) and beyond, and checks which closed formula
// reproduces it, so the Rust port implements the right one.
static void TimeSpanProbe(string file)
{
    var values = new List<double> { 0, 1e-7, 9.999999999999999e-8, 1.0000000000000001e-7, 2e-7, 3e-7, 1.5e-7, 0.1, 0.3, 1, 1.23456789, 1e-3, 4.7e-4, 0.03 };
    ulong state = 0x9E3779B97F4A7C15;
    double Next()
    {
        state ^= state >> 12; state ^= state << 25; state ^= state >> 27;
        return (state * 0x2545F4914F6CDD1D >> 11) * (1.0 / (1UL << 53));
    }
    while (values.Count < 4000)
    {
        double step = Math.Pow(10, -4 + 4 * Next());       // 1e-4 … 1 m
        double vx = 15 + 1485 * Next();                     // m/s
        values.Add(step / vx);
        values.Add(Math.Pow(10, -9 + 13 * Next()));         // 1e-9 … 1e4 s, wide range
        // values a hair around a tick boundary
        double ticks = Math.Floor(1 + 1e6 * Next());
        values.Add(ticks / 1e7);
        values.Add(BitConverter.Int64BitsToDouble(BitConverter.DoubleToInt64Bits(ticks / 1e7) - 1));
        values.Add(BitConverter.Int64BitsToDouble(BitConverter.DoubleToInt64Bits(ticks / 1e7) + 1));
    }

    int divide = 0, multiply = 0;
    using var w = new StreamWriter(file);
    w.WriteLine($"# TimeSpan.FromSeconds(x).TotalSeconds on {System.Runtime.InteropServices.RuntimeInformation.FrameworkDescription}");
    w.WriteLine("# x\tticks\tTotalSeconds");
    foreach (double x in values)
    {
        var ts = TimeSpan.FromSeconds(x);
        double total = ts.TotalSeconds;
        w.WriteLine($"{Bits(x)}\t{ts.Ticks.ToString(CultureInfo.InvariantCulture)}\t{Bits(total)}");
        long truncated = (long)(x * 1e7);
        if (truncated != ts.Ticks)
            Console.WriteLine($"ticks differ from (long)(x * 1e7): x={x:R} ticks={ts.Ticks} truncated={truncated}");
        if (BitConverter.DoubleToInt64Bits(truncated / 1e7) == BitConverter.DoubleToInt64Bits(total)) divide++;
        if (BitConverter.DoubleToInt64Bits(truncated * 1e-7) == BitConverter.DoubleToInt64Bits(total)) multiply++;
    }
    Console.WriteLine($"{System.Runtime.InteropServices.RuntimeInformation.FrameworkDescription}: {values.Count} values; " +
        $"TotalSeconds == (long)(x*1e7) / 1e7 for {divide}, == (long)(x*1e7) * 1e-7 for {multiply}");
}
