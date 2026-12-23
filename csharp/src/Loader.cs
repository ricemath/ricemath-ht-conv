using System;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.HtConv;

/// <summary>Finds the native library and reports the version of the C library.</summary>
public static partial class HtConv
{
    /// <summary>The name of the environment variable that holds the path of the native library.</summary>
    public const string LibraryVariable = "RICEMATH_HT_CONV_LIB";

    private static readonly object Gate = new();
    private static bool resolverSet;

    static HtConv()
    {
        EnsureResolver();
    }

    /// <summary>Gets the version of the C library.</summary>
    /// <returns>The version text.</returns>
    public static string Version()
    {
        return Marshal.PtrToStringUTF8(Native.rm_htconv_version()) ?? string.Empty;
    }

    internal static void EnsureResolver()
    {
        lock (Gate)
        {
            if (resolverSet)
            {
                return;
            }

            NativeLibrary.SetDllImportResolver(typeof(HtConv).Assembly, Resolve);
            resolverSet = true;
        }
    }

    internal static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return "ricemath_ht_conv_capi.dll";
        }

        return OperatingSystem.IsMacOS() ? "libricemath_ht_conv_capi.dylib" : "libricemath_ht_conv_capi.so";
    }

    private static string Rid()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture switch
        {
            Architecture.Arm64 => "arm64",
            Architecture.X86 => "x86",
            _ => "x64",
        };
        return os + "-" + arch;
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Library)
        {
            return IntPtr.Zero;
        }

        string file = FileName();
        string? configured = Environment.GetEnvironmentVariable(LibraryVariable);
        if (!string.IsNullOrEmpty(configured))
        {
            if (NativeLibrary.TryLoad(configured, out IntPtr handle))
            {
                return handle;
            }

            throw new DllNotFoundException(
                $"{LibraryVariable} is set to \"{configured}\" but the library cannot be loaded; expected the file {file}.");
        }

        string baseDir = Path.GetDirectoryName(assembly.Location) ?? AppContext.BaseDirectory;
        foreach (string candidate in new[]
        {
            Path.Combine(baseDir, "runtimes", Rid(), "native", file),
            Path.Combine(AppContext.BaseDirectory, "runtimes", Rid(), "native", file),
            Path.Combine(baseDir, file),
        })
        {
            if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out IntPtr found))
            {
                return found;
            }
        }

        if (NativeLibrary.TryLoad(file, assembly, path, out IntPtr system))
        {
            return system;
        }

        throw new DllNotFoundException(
            $"The native library {file} was not found. Set the environment variable {LibraryVariable} to the full path of {file}.");
    }
}

internal static partial class Native
{
    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(System.Runtime.CompilerServices.CallConvCdecl) })]
    internal static partial IntPtr rm_htconv_version();
}
