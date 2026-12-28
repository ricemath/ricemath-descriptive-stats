<?php

declare(strict_types=1);

namespace RiceMath\DescriptiveStats;

/** Find and load the C library. */
final class Library
{
    private static ?\FFI $ffi = null;

    /** Return the FFI object; load the library at the first call. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load();
    }

    /** Return the file names to try, in order: the variable, php/lib/, the system search. */
    public static function candidates(): array
    {
        $name = match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_descriptive_stats_capi.dylib',
            'Windows' => 'ricemath_descriptive_stats_capi.dll',
            default => 'libricemath_descriptive_stats_capi.so',
        };
        $list = [];
        $env = getenv('RICEMATH_DESCRIPTIVE_STATS_LIB');
        if (is_string($env) && $env !== '') {
            $list[] = $env;
        }
        $list[] = dirname(__DIR__) . '/lib/' . $name;
        $list[] = $name;
        return $list;
    }

    private static function load(): \FFI
    {
        if (!extension_loaded('ffi')) {
            throw StatsException::notLoaded('the PHP extension ffi is not loaded');
        }
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach (self::candidates() as $path) {
            $local = str_contains($path, '/') || str_contains($path, '\\');
            if ($local && !is_file($path)) {
                $tried[] = $path . ' (no such file)';
                continue;
            }
            try {
                return \FFI::cdef($declarations, $path);
            } catch (\FFI\Exception $error) {
                $tried[] = $path . ' (' . $error->getMessage() . ')';
            }
        }
        throw StatsException::notLoaded(implode('; ', $tried));
    }
}
