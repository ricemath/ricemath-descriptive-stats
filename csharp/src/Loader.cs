#nullable enable
using System;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.DescriptiveStats;

internal static partial class Native
{
    /// <summary>The environment variable that names the library file.</summary>
    internal const string Variable = "RICEMATH_DESCRIPTIVE_STATS_LIB";

    static Native() => NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_descriptive_stats_capi.dll" :
        OperatingSystem.IsMacOS() ? "libricemath_descriptive_stats_capi.dylib" :
        "libricemath_descriptive_stats_capi.so";

    private static string Rid
    {
        get
        {
            string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
            string arch = RuntimeInformation.OSArchitecture == Architecture.Arm64 ? "arm64" : "x64";
            return os + "-" + arch;
        }
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Lib)
        {
            return IntPtr.Zero;
        }

        string? file = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(file))
        {
            if (NativeLibrary.TryLoad(file, out IntPtr named))
            {
                return named;
            }

            throw new DllNotFoundException(
                $"The file named by {Variable} ({file}) cannot be loaded; expected a file named {FileName}.");
        }

        string baseDir = AppContext.BaseDirectory;
        foreach (string candidate in new[]
        {
            Path.Combine(baseDir, "runtimes", Rid, "native", FileName),
            Path.Combine(baseDir, FileName),
        })
        {
            if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out IntPtr packaged))
            {
                return packaged;
            }
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out IntPtr system))
        {
            return system;
        }

        throw new DllNotFoundException(
            $"The library {FileName} was not found. Set {Variable} to the full path of the file {FileName}.");
    }
}
