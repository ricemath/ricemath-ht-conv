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
            ("errors", Errors),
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
