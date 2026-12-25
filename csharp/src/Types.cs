using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.HtConv;

/// <summary>A result in double precision.</summary>
/// <param name="Value">The value of the formula.</param>
/// <param name="OutOfRange">Zero when all inputs are inside the validity range; else the range code of the first input outside it.</param>
public readonly record struct Estimate(double Value, int OutOfRange)
{
    /// <summary>Gets a value that is true when an input is outside the validity range.</summary>
    public bool IsOutOfRange => OutOfRange != 0;
}

/// <summary>A result in single precision.</summary>
/// <param name="Value">The value of the formula.</param>
/// <param name="OutOfRange">Zero when all inputs are inside the validity range; else the range code of the first input outside it.</param>
public readonly record struct EstimateF32(float Value, int OutOfRange)
{
    /// <summary>Gets a value that is true when an input is outside the validity range.</summary>
    public bool IsOutOfRange => OutOfRange != 0;
}

/// <summary>The direction of heat flow at the wall.</summary>
public enum HeatFlow
{
    /// <summary>The wall heats the fluid.</summary>
    ToFluid = 0,

    /// <summary>The wall cools the fluid.</summary>
    FromFluid = 1,
}

/// <summary>The layout of a tube bank.</summary>
public enum TubeLayout
{
    /// <summary>In-line tubes.</summary>
    Aligned = 0,

    /// <summary>Staggered tubes.</summary>
    Staggered = 1,
}

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>An input is invalid.</summary>
    InvalidInput = 1,

    /// <summary>The inputs are valid but there is no value.</summary>
    NoValue = 2,

    /// <summary>An input is out of range.</summary>
    OutOfRange = 3,

    /// <summary>A pointer argument is null.</summary>
    NullPointer = 4,

    /// <summary>The core function panicked.</summary>
    Panic = 5,

    /// <summary>An error that this version does not know.</summary>
    UnknownError = 6,

    /// <summary>A standard deviation is negative, infinite or NaN.</summary>
    BadStdDev = 7,

    /// <summary>The correlation matrix is not valid.</summary>
    BadCorrelation = 8,
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeEstimate
{
    public double Value;
    public int OutOfRange;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeEstimateF32
{
    public float Value;
    public int OutOfRange;
}

[InlineArray(32)]
internal struct Field32
{
    private byte element;
}

[InlineArray(128)]
internal struct Reason128
{
    private byte element;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public Field32 Field;
    public Reason128 Reason;
}
