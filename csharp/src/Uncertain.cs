using System;
using System.Collections.Generic;
using System.Globalization;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.HtConv;

/// <summary>A measured number: a value and its standard deviation.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation, in the unit of the value; 0 is an exact input.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Makes an exact input (standard deviation 0).</summary>
    /// <param name="value">The value.</param>
    /// <returns>The measured number.</returns>
    public static Measured Exact(double value) => new(value, 0.0);

    /// <summary>Gets a value that is true when the standard deviation is finite and not negative.</summary>
    public bool IsValid => double.IsFinite(StdDev) && StdDev >= 0.0;

    /// <summary>Throws when the standard deviation is negative, infinite or NaN.</summary>
    /// <returns>This number.</returns>
    public Measured Check() =>
        IsValid ? this : throw HtConvException.Create(ErrorKind.BadStdDev, -1, "std_dev", "std_dev must be finite and not negative");
}

/// <summary>An uncertain result: value, standard deviation, gradient and warnings.</summary>
public sealed class UncertainEstimate
{
    private readonly double value;
    private readonly double stdDev;
    private readonly string reason;

    internal UncertainEstimate(double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, string reason)
    {
        this.value = value;
        this.stdDev = stdDev;
        Gradient = gradient;
        Warnings = warnings;
        this.reason = reason;
    }

    /// <summary>Gets a value that is false when this output is unavailable.</summary>
    public bool IsAvailable => reason.Length == 0;

    /// <summary>Gets the value; it has the bits of the plain result. Throws when the output is unavailable.</summary>
    public double Value => IsAvailable ? value : throw Unavailable();

    /// <summary>Gets the standard deviation of the value. Throws when the output is unavailable.</summary>
    public double StdDev => IsAvailable ? stdDev : throw Unavailable();

    /// <summary>Gets the partial derivatives of the value for each input, in the order of the plain function.</summary>
    public IReadOnlyList<double> Gradient { get; }

    /// <summary>Gets the warnings, for example a near_limit warning that names an input.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Gets the reason why the output is unavailable; empty when it is available.</summary>
    public string UnavailableReason => reason;

    /// <inheritdoc />
    public override string ToString()
    {
        string text = IsAvailable
            ? value.ToString("R", CultureInfo.InvariantCulture) + " +/- " + stdDev.ToString("R", CultureInfo.InvariantCulture)
            : "unavailable: " + reason;
        return Warnings.Count == 0 ? text : text + " (warning: " + string.Join("; ", Warnings) + ")";
    }

    private HtConvException Unavailable() => HtConvException.Create(ErrorKind.NoValue, -1, string.Empty, reason);
}

internal static class Uncertain
{

    internal static ref readonly double Matrix(ReadOnlySpan<double> correlation) =>
        ref correlation.IsEmpty ? ref Unsafe.NullRef<double>() : ref MemoryMarshal.GetReference(correlation);

    internal static void CheckShape(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> correlation, int n)
    {
        if (value.Length != n || stdDev.Length != n)
        {
            throw new ArgumentException("value and stdDev must each hold " + n.ToString(CultureInfo.InvariantCulture) + " numbers");
        }

        if (!correlation.IsEmpty && correlation.Length != n * n)
        {
            throw HtConvException.Create(ErrorKind.BadCorrelation, -1, "correlation", "the matrix must be empty or hold n * n numbers");
        }
    }

    internal static UncertainEstimate Finish(int status, in NativeDetail detail, double value, double stdDev, int note, double[] gradient, string[] names)
    {
        if (status != 0)
        {
            throw HtConvException.FromStatus(status, in detail);
        }

        var warnings = new List<string>();
        string reason = string.Empty;
        int kind = note & 255;
        int place = (note >> 8) - 1;
        string input = place >= 0 && place < names.Length ? names[place] : null!;
        if (kind == 1)
        {
            warnings.Add(input is null ? "near_limit: seam" : "near_limit: " + input);
        }
        else if (kind == 2)
        {
            reason = input is null ? "the uncertainty of this output is unavailable" : "the uncertainty of this output is unavailable near input " + input;
        }

        return new UncertainEstimate(value, stdDev, gradient, warnings, reason);
    }
}
