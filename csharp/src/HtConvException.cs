using System;
using System.Text;

namespace RiceMath.HtConv;

/// <summary>The error of a call of the C library.</summary>
public sealed class HtConvException : Exception
{
    private HtConvException(ErrorKind kind, int argumentPosition, NativeDetail detail)
        : base(Describe(kind, detail))
    {
        Kind = kind;
        ArgumentPosition = argumentPosition;
        Set = detail.Set;
        Expected = detail.Expected;
        Found = detail.Found;
        Index = detail.Index;
        ExpectedValue = detail.ExpectedValue;
        FoundValue = detail.FoundValue;
        Field = Text(detail.Field);
        Reason = Text(detail.Reason);
    }

    private HtConvException(ErrorKind kind, int argumentPosition, string field, string reason)
        : base(kind + (field.Length > 0 ? " " + field : string.Empty) + (reason.Length > 0 ? ": " + reason : string.Empty))
    {
        Kind = kind;
        ArgumentPosition = argumentPosition;
        Field = field;
        Reason = reason;
    }

    /// <summary>Gets the error kind.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the zero-based position of the named argument, or -1 when the error names none.</summary>
    public int ArgumentPosition { get; }

    /// <summary>Gets the bit set of the detail members that are valid (1 expected, 2 found, 4 index, 8 expected value, 16 found value).</summary>
    public uint Set { get; }

    /// <summary>Gets the expected count.</summary>
    public ulong Expected { get; }

    /// <summary>Gets the count that was found.</summary>
    public ulong Found { get; }

    /// <summary>Gets the index of the element that caused the error.</summary>
    public ulong Index { get; }

    /// <summary>Gets the expected value.</summary>
    public double ExpectedValue { get; }

    /// <summary>Gets the value that was found.</summary>
    public double FoundValue { get; }

    /// <summary>Gets the name of the argument that caused the error; empty when there is none.</summary>
    public string Field { get; }

    /// <summary>Gets the reason in plain words; empty when there is none.</summary>
    public string Reason { get; }

    internal static HtConvException Create(ErrorKind kind, int argumentPosition, string field, string reason) =>
        new(kind, argumentPosition, field, reason);

    internal static HtConvException FromStatus(int status, in NativeDetail detail)
    {
        int kindNumber = status & 255;
        ErrorKind kind = kindNumber is >= 1 and <= 8 ? (ErrorKind)kindNumber : ErrorKind.UnknownError;
        int position = (status >> 8) - 1;
        return new HtConvException(kind, position, detail);
    }

    private static string Describe(ErrorKind kind, NativeDetail detail)
    {
        string field = Text(detail.Field);
        string reason = Text(detail.Reason);
        string text = kind.ToString();
        if (field.Length > 0)
        {
            text += " " + field;
        }

        return reason.Length > 0 ? text + ": " + reason : text;
    }

    private static string Text<T>(in T buffer)
        where T : struct
    {
        ReadOnlySpan<byte> bytes = System.Runtime.InteropServices.MemoryMarshal.AsBytes(
            System.Runtime.InteropServices.MemoryMarshal.CreateReadOnlySpan(ref System.Runtime.CompilerServices.Unsafe.AsRef(in buffer), 1));
        int length = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(length < 0 ? bytes : bytes[..length]);
    }
}
