using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using RiceMath.HtConv;

namespace RiceMath.HtConv.Tests;

internal static class Program
{
    private static readonly string Root = FindRoot();

    private static int Main()
    {
        int failures = 0;
#if PACKAGE_REPLAY
        if (!string.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_HT_CONV_LIB")))
        {
            Console.WriteLine("FAIL package replay: RICEMATH_HT_CONV_LIB must not be set");
            return 1;
        }
#else
        if (string.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_HT_CONV_LIB")))
        {
            string built = Path.Combine(Root, "target", "release", "libricemath_ht_conv_capi.so");
            if (File.Exists(built))
            {
                Environment.SetEnvironmentVariable("RICEMATH_HT_CONV_LIB", built);
            }
        }
#endif

        foreach ((string name, Action test) in new (string, Action)[]
        {
            ("header coverage", Coverage),
            ("replay f64", () => Replay(false)),
            ("replay f32", () => Replay(true)),
            ("phase change replay f64", () => PhaseChange(false)),
            ("phase change replay f32", () => PhaseChange(true)),
            ("phase change invalid input", PhaseChangeInvalid),
            ("errors", Errors),
            ("plain overloads not ambiguous", PlainOverloads),
            ("uncertain replay", UncertainReplay),
            ("readme uncertain example", ReadmeUncertain),
            ("uncertain warnings and errors", UncertainEdges),
            ("four threads", Threads),
            ("version", () => Check(HtConv.Version().Length > 0, "version")),
        })
        {
            try
            {
                test();
                Console.WriteLine("PASS " + name);
            }
            catch (Exception e)
            {
                failures++;
                Console.WriteLine("FAIL " + name + ": " + e.Message);
            }
        }

        return failures == 0 ? 0 : 1;
    }

    private static string FindRoot()
    {
        string? dir = AppContext.BaseDirectory;
        while (dir != null && !File.Exists(Path.Combine(dir, "capi", "include", "ricemath_htconv.h")))
        {
            dir = Path.GetDirectoryName(dir);
        }

        return dir ?? throw new InvalidOperationException("repository root not found");
    }

    private static void Check(bool ok, string what)
    {
        if (!ok)
        {
            throw new InvalidOperationException(what);
        }
    }

    private static string Pascal(string snake) => string.Concat(snake.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static void Coverage()
    {
        string header = File.ReadAllText(Path.Combine(Root, "capi", "include", "ricemath_htconv.h"));
        string readme = File.ReadAllText(Path.Combine(Root, "csharp", "README.md"));
        var methods = typeof(HtConv).GetMethods(BindingFlags.Public | BindingFlags.Static).Select(m => m.Name).ToHashSet();
        var listed = new HashSet<string> { "rm_htconv_error_kind", "rm_htconv_error_kind_name" };
        int seen = 0;
        foreach (Match m in Regex.Matches(header, @"^(?:int32_t|const char \*) (rm_htconv_\w+)\(", RegexOptions.Multiline))
        {
            string name = m.Groups[1].Value;
            // The ratio and i64 forms of this language come with its own task.
            string plain = Regex.Replace(name, "_(ratio|i64)$", string.Empty);
            if (plain != name && Regex.IsMatch(header, @"^(?:int32_t|const char \*) " + plain + @"\(", RegexOptions.Multiline))
            {
                continue;
            }

            string baseName = Regex.Replace(name["rm_htconv_".Length..], "_f32$", string.Empty);
            bool f32 = name.EndsWith("_f32", StringComparison.Ordinal);
            string method = Pascal(baseName);
            bool has = methods.Contains(method) || (f32 && methods.Contains(method + "F32"));
            Check(has || (listed.Contains(name) && readme.Contains(name, StringComparison.Ordinal)), "no method or listed reason for " + name);
            seen++;
        }

        Check(seen >= 120, "header functions found: " + seen);
    }

    private static double Num(string s) => double.Parse(s.Replace("inf", "Infinity").Replace("nan", "NaN"), CultureInfo.InvariantCulture);

    private static void Replay(bool f32)
    {
        string file = Path.Combine(Root, "tests", "fixtures", f32 ? "values_f32.tsv" : "values.tsv");
        string[] ranges = { "in", "re", "pr", "ra", "re_c", "viscosity_ratio", "h_over_l", "st_over_sl", "pe", "gz" };
        int count = 0;
        foreach (string line in File.ReadLines(file))
        {
            if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal))
            {
                continue;
            }

            string[] row = line.Split('\t');
            string name = Pascal(row[0]);
            MethodInfo method = typeof(HtConv).GetMethods(BindingFlags.Public | BindingFlags.Static)
                .First(m => (m.Name == name || (f32 && m.Name == name + "F32")) && m.ReturnType == (f32 ? typeof(EstimateF32) : typeof(Estimate)));
            ParameterInfo[] ps = method.GetParameters();
            object?[] args = new object?[ps.Length];
            int numeric = 2;
            for (int i = 0; i < ps.Length; i++)
            {
                Type t = ps[i].ParameterType;
                if (t == typeof(HeatFlow))
                {
                    args[i] = row[1] == "from_fluid" ? HeatFlow.FromFluid : HeatFlow.ToFluid;
                }
                else if (t == typeof(TubeLayout))
                {
                    args[i] = row[1].StartsWith("staggered", StringComparison.Ordinal) ? TubeLayout.Staggered : TubeLayout.Aligned;
                }
                else if (t == typeof(uint))
                {
                    args[i] = uint.Parse(row[1].Split('/')[1], CultureInfo.InvariantCulture);
                }
                else if (t == typeof(bool))
                {
                    args[i] = Num(row[numeric++]) != 0;
                }
                else
                {
                    double v = Num(row[numeric++]);
                    args[i] = t == typeof(float) ? (object)(float)v : (object)v;
                }
            }

            try
            {
                object result;
                try
                {
                    result = method.Invoke(null, args)!;
                }
                catch (ArgumentException bad)
                {
                    throw new InvalidOperationException(method + " " + string.Join(",", args) + ": " + bad.Message);
                }

                Check(row[7] == "-", "expected error " + row[7] + " in " + row[0]);
                double value = f32 ? ((EstimateF32)result).Value : ((Estimate)result).Value;
                int range = f32 ? ((EstimateF32)result).OutOfRange : ((Estimate)result).OutOfRange;
                double oracle = Num(row[8]);
                double tol = Num(row[11]) * Math.Pow(2, f32 ? -23 : -52) * Num(row[10]);
                Check(Math.Abs(value - oracle) <= tol, $"{row[0]} value {value} oracle {oracle}");
                Check(row[12] == (range < ranges.Length ? ranges[range] : "other"), $"{row[0]} range {range}");
            }
            catch (TargetInvocationException wrapped) when (wrapped.InnerException is HtConvException e)
            {
                Check(row[7] != "-", "unexpected error " + e.Message + " in " + line);
                if (row[7] == "NoValue")
                {
                    Check(e.Kind == ErrorKind.NoValue, "kind " + e.Kind);
                }
                else
                {
                    Check(e.Kind == ErrorKind.InvalidInput && row[7] == "InvalidInput:" + e.Field, "invalid " + e.Field + " vs " + row[7]);
                }
            }

            count++;
        }

        Check(count > 3000, "rows replayed: " + count);
    }

    private static void PhaseChange(bool f32)
    {
        string file = Path.Combine(Root, "tests", "data", "phase_change", "phase_change.tsv");
        double eps = Math.Pow(2, f32 ? -23 : -52);
        int count = 0;
        foreach (string line in File.ReadLines(file).Where(l => !l.StartsWith('#') && !l.StartsWith("function", StringComparison.Ordinal)))
        {
            string[] row = line.Split('\t');
            double[] v = row.Skip(1).Take(11).Select(Num).ToArray();
            double actual = PhaseCall(row[0], v, f32);
            double expected = Num(row[12]);
            Check(Math.Abs(actual - expected) <= Num(row[13]) * eps * Math.Abs(expected), $"{row[0]} value {actual} oracle {expected}");
            count++;
        }

        Check(count >= 90, "rows replayed: " + count);
    }

    private static double PhaseCall(string name, double[] v, bool f32)
    {
        double a = v[8], b = v[9], c = v[10];
        double[] f = v[..8];
        if (f32)
        {
            float[] g = f.Select(x => (float)x).ToArray();
            float fa = (float)a, fb = (float)b, fc = (float)c;
            return name switch
            {
                "rohsenow_heat_flux" => HtConv.RohsenowHeatFlux(g[0], g[1], g[2], g[3], g[4], g[5], g[6], g[7], fa, fb, fc).Value,
                "rohsenow_excess_temperature" => HtConv.RohsenowExcessTemperature(g[0], g[1], g[2], g[3], g[4], g[5], g[6], g[7], fa, fb, fc).Value,
                "zuber_critical_heat_flux" => HtConv.ZuberCriticalHeatFlux(g[0], g[1], g[2], g[3], g[4], g[5], g[6], g[7], fa).Value,
                "zuber_large_plate_constant" => HtConv.ZuberLargePlateConstantF32(),
                "inclined_plate_gravity" => HtConv.InclinedPlateGravity(g[7], fa).Value,
                "nusselt_film_thickness" => HtConv.NusseltFilmThickness(g[0], g[1], g[2], g[3], g[4], g[5], g[6], g[7], fa, fb).Value,
                "nusselt_film_local_coefficient" => HtConv.NusseltFilmLocalCoefficient(g[0], g[1], g[2], g[3], g[4], g[5], g[6], g[7], fa, fb).Value,
                "nusselt_film_condensation_plate" => HtConv.NusseltFilmCondensationPlate(g[0], g[1], g[2], g[3], g[4], g[5], g[6], g[7], fa, fb).Value,
                "condensate_flow_per_width" => HtConv.CondensateFlowPerWidth(fa, fb, fc, g[5]).Value,
                "film_reynolds_number" => HtConv.FilmReynoldsNumber(fa, g[2]).Value,
                _ => throw new InvalidOperationException("unknown function " + name),
            };
        }

        return name switch
        {
            "rohsenow_heat_flux" => HtConv.RohsenowHeatFlux(f[0], f[1], f[2], f[3], f[4], f[5], f[6], f[7], a, b, c).Value,
            "rohsenow_excess_temperature" => HtConv.RohsenowExcessTemperature(f[0], f[1], f[2], f[3], f[4], f[5], f[6], f[7], a, b, c).Value,
            "zuber_critical_heat_flux" => HtConv.ZuberCriticalHeatFlux(f[0], f[1], f[2], f[3], f[4], f[5], f[6], f[7], a).Value,
            "zuber_large_plate_constant" => HtConv.ZuberLargePlateConstant(),
            "inclined_plate_gravity" => HtConv.InclinedPlateGravity(f[7], a).Value,
            "nusselt_film_thickness" => HtConv.NusseltFilmThickness(f[0], f[1], f[2], f[3], f[4], f[5], f[6], f[7], a, b).Value,
            "nusselt_film_local_coefficient" => HtConv.NusseltFilmLocalCoefficient(f[0], f[1], f[2], f[3], f[4], f[5], f[6], f[7], a, b).Value,
            "nusselt_film_condensation_plate" => HtConv.NusseltFilmCondensationPlate(f[0], f[1], f[2], f[3], f[4], f[5], f[6], f[7], a, b).Value,
            "condensate_flow_per_width" => HtConv.CondensateFlowPerWidth(a, b, c, f[5]).Value,
            "film_reynolds_number" => HtConv.FilmReynoldsNumber(a, f[2]).Value,
            _ => throw new InvalidOperationException("unknown function " + name),
        };
    }

    private static void PhaseChangeInvalid()
    {
        HtConvException e = Capture(() => HtConv.RohsenowHeatFlux(960.0, 0.5, 0.000244140625, 0.625, 4224.0, 2257000.0, 0.0625, 9.75, 0.015625, 1.0, -1.0));
        Check(e.Kind == ErrorKind.InvalidInput, "rohsenow kind " + e.Kind);
        HtConvException g = Capture(() => HtConv.InclinedPlateGravity(9.75f, 2.0f));
        Check(g.Kind == ErrorKind.InvalidInput, "inclined kind " + g.Kind);
    }

    private static void Errors()
    {
        HtConvException e = Capture(() => HtConv.ColburnNusselt(-1.0, 0.7));
        Check(e.Kind == ErrorKind.InvalidInput && e.Field == "re" && e.ArgumentPosition == 0, "colburn error " + e.Message);
        Check(e.Reason.Length > 0 && e.Message.Contains("InvalidInput", StringComparison.Ordinal), "message " + e.Message);
        HtConvException g = Capture(() => HtConv.ColburnNusselt(float.NaN, 0.7f));
        Check(g.Kind == ErrorKind.InvalidInput, "f32 error");
        Check(HtConv.ColburnNusselt(1000.0, 0.7).Value > 0, "process still works after errors");
    }

    private static HtConvException Capture(Action call)
    {
        try
        {
            call();
        }
        catch (HtConvException e)
        {
            return e;
        }

        throw new InvalidOperationException("missing error");
    }

    private static void PlainOverloads()
    {
        double d = HtConv.ColburnNusselt(5000.0, 0.7).Value;
        float f = HtConv.ColburnNusselt(5000.0f, 0.7f).Value;
        Check(d > 0.0 && f > 0.0f, "plain calls");
        Check(HtConv.DittusBoelterNusselt(1e5, 4.0, HeatFlow.ToFluid).Value > 0.0, "plain double with choice");
        Check(HtConv.DittusBoelterNusselt(1e5f, 4.0f, HeatFlow.ToFluid).Value > 0.0f, "plain float with choice");
    }

    private static void UncertainReplay()
    {
        int rows = 0;
        foreach (string line in File.ReadLines(Path.Combine(Root, "tests", "data", "uncertain_reference.tsv")).Skip(2))
        {
            string[] c = line.Split('\t');
            string[] parts = c[0].Split(':');
            double[] x = c[1].Split(',').Select(Num).ToArray();
            double[] want = c[3].Split(',').Select(Num).ToArray();
            object? choice = parts.Length == 1 ? null : parts[1] switch
            {
                "to_fluid" => HeatFlow.ToFluid,
                "from_fluid" => HeatFlow.FromFluid,
                "aligned" => TubeLayout.Aligned,
                "staggered" => TubeLayout.Staggered,
                "assisting" => true,
                "opposing" => false,
                _ => throw new InvalidOperationException("choice " + parts[1]),
            };
            string name = Pascal(parts[0]);
            var all = typeof(HtConv).GetMethods(BindingFlags.Public | BindingFlags.Static).Where(m => m.Name == name).ToList();
            var plainMethod = all.Single(m => m.ReturnType == typeof(Estimate));
            var uncertainMethod = all.Single(m => m.ReturnType == typeof(UncertainEstimate));
            object?[] plainArgs = Arguments(plainMethod, x, choice, exact: false, uncertain: false);
            double plain = ((Estimate)plainMethod.Invoke(null, plainArgs)!).Value;
            var u = (UncertainEstimate)uncertainMethod.Invoke(null, Arguments(uncertainMethod, x, choice, exact: true, uncertain: true))!;
            Check(BitConverter.DoubleToInt64Bits(u.Value) == BitConverter.DoubleToInt64Bits(plain), "bits " + c[0]);
            Check(u.StdDev == 0.0, "exact std_dev " + c[0]);
            Check(Math.Abs(u.Value / Num(c[2]) - 1.0) <= 1e-9, "value " + line);
            Check(u.Gradient.Count == want.Length, "gradient length " + c[0]);
            for (int i = 0; i < want.Length; i++)
            {
                Check(Math.Abs(u.Gradient[i] - want[i]) <= 1e-9 * Math.Max(Math.Abs(want[i]), 1e-300), "gradient " + line);
            }

            rows++;
        }

        Check(rows >= 100, "rows replayed: " + rows);
    }

    private static void ReadmeUncertain()
    {
        double plain = HtConv.ColburnNusselt(20000.0, 0.8).Value;
        UncertainEstimate r = HtConv.ColburnNusselt(new Measured(20000.0, 200.0), new Measured(0.8, 0.06));
        string output = $"plain = {plain:F4}\nvalue = {r.Value:F4}, std_dev = {r.StdDev:F4}\n" + string.Concat(r.Warnings.Select(w => w + "\n"));
        string readme = File.ReadAllText(Path.Combine(Root, "csharp", "README.md")).Replace("\r\n", "\n");
        int at = readme.IndexOf("## Numbers with an uncertainty", StringComparison.Ordinal);
        Check(at >= 0, "readme section");
        string block = readme[(readme.IndexOf("Output:\n\n```\n", at, StringComparison.Ordinal) + "Output:\n\n```\n".Length)..];
        block = block[..block.IndexOf("```", StringComparison.Ordinal)];
        Check(block == output, "readme output differs: " + output);
        Check(readme.Contains("Plain calls do not change.", StringComparison.Ordinal), "sentence");
    }

    private static object?[] Arguments(MethodInfo method, double[] x, object? choice, bool exact, bool uncertain)
    {
        int next = 0;
        return method.GetParameters().Select(p =>
            p.ParameterType == typeof(double) ? x[next++]
            : p.ParameterType == typeof(Measured) ? (object)Measured.Exact(x[next++])
            : choice).ToArray();
    }

    private static void UncertainEdges()
    {
        // The input pr is within 2 std_dev of its lower limit 0.7: the result is complete and the warning names it.
        UncertainEstimate near = HtConv.ColburnNusselt(new Measured(20000.0, 10.0), new Measured(0.8, 0.06));
        Check(near.IsAvailable, "available");
        Check(near.Warnings.Count > 0 && near.Warnings[0].Contains("pr", StringComparison.Ordinal), "near_limit names pr");
        Check(near.ToString().Contains("near_limit", StringComparison.Ordinal), "ToString shows the warning");
        Check(near.StdDev > 0.0, "std_dev positive");

        UncertainEstimate quiet = HtConv.ColburnNusselt(new Measured(20000.0, 10.0), new Measured(0.9, 0.001));
        Check(quiet.Warnings.Count == 0, "no warning inside the range");

        // Correlation: full correlation of two inputs changes the std_dev from the independent one.
        double[] value = { 20000.0, 0.9 };
        double[] sd = { 50.0, 0.05 };
        var independent = HtConv.ColburnNusseltPropagate(value, sd, default);
        var linked = HtConv.ColburnNusseltPropagate(value, sd, new[] { 1.0, 1.0, 1.0, 1.0 });
        double g0 = independent.Gradient[0] * sd[0];
        double g1 = independent.Gradient[1] * sd[1];
        Check(Math.Abs(independent.StdDev - Math.Sqrt((g0 * g0) + (g1 * g1))) <= 1e-12 * independent.StdDev, "variance sum");
        Check(Math.Abs(linked.StdDev - Math.Abs(g0 + g1)) <= 1e-12 * linked.StdDev, "linked variance");

        foreach (double bad in new[] { -1.0, double.NaN, double.PositiveInfinity })
        {
            try
            {
                HtConv.ColburnNusselt(new Measured(20000.0, bad), Measured.Exact(0.9));
                throw new InvalidOperationException("no error for std_dev " + bad);
            }
            catch (HtConvException e)
            {
                Check(e.Kind == ErrorKind.BadStdDev && e.Message.Contains("std_dev", StringComparison.Ordinal), "bad std_dev message: " + e.Message);
            }

            try
            {
                new Measured(1.0, bad).Check();
                throw new InvalidOperationException("Check accepted " + bad);
            }
            catch (HtConvException e)
            {
                Check(e.Kind == ErrorKind.BadStdDev, "Check kind");
            }
        }

        try
        {
            HtConv.ColburnNusselt(Measured.Exact(-1.0), Measured.Exact(0.7));
            throw new InvalidOperationException("no error for a nominal value outside the range");
        }
        catch (HtConvException)
        {
        }
    }

    private static void Threads()
    {
        double expected = HtConv.ColburnNusselt(5000.0, 0.7).Value;
        int bad = 0;
        Parallel.For(0, 4, new ParallelOptions { MaxDegreeOfParallelism = 4 }, _ =>
        {
            for (int i = 0; i < 2000; i++)
            {
                if (HtConv.ColburnNusselt(5000.0, 0.7).Value != expected)
                {
                    System.Threading.Interlocked.Increment(ref bad);
                }

                try
                {
                    HtConv.ColburnNusselt(-1.0, 0.7);
                    System.Threading.Interlocked.Increment(ref bad);
                }
                catch (HtConvException)
                {
                }
            }
        });
        Check(bad == 0, "thread failures: " + bad);
    }
}
