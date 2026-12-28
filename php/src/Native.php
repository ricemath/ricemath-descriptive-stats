<?php

declare(strict_types=1);

namespace RiceMath\DescriptiveStats;

/**
 * Marshal the arguments of one C call. The spec of a call has one token for each C parameter:
 * in:T:name and io:T:name are arrays (read only and read-write), s is a number, st is a State,
 * L:i+j and G:i are the length of the arrays at the positions i and j, O:T and S:Class and
 * N:Type are the outputs, and D is the error detail.
 */
final class Native
{
    /** Call a C function; the arguments are those of the PHP wrapper. */
    public static function call(string $function, string $spec, array $args): mixed
    {
        $ffi = Library::ffi();
        $tokens = explode(' ', $spec);
        $c = [];
        $buffers = [];
        $next = 0;
        $out = null;
        $detail = null;
        foreach ($tokens as $pos => $token) {
            $kind = explode(':', $token);
            if ($kind[0] === 'in' || $kind[0] === 'io') {
                $buffers[$pos] = [self::fill($ffi, $kind[1], $args[$next]), $next, $kind[0] === 'io', $kind[2], count($args[$next])];
                $next++;
            } elseif ($kind[0] === 's' || $kind[0] === 'st') {
                $next++;
            }
        }
        $next = 0;
        foreach ($tokens as $pos => $token) {
            $kind = explode(':', $token);
            switch ($kind[0]) {
                case 'in':
                case 'io':
                    $c[$pos] = $buffers[$pos][0];
                    $next++;
                    break;
                case 's':
                    $c[$pos] = $args[$next++];
                    break;
                case 'st':
                    $c[$pos] = \FFI::addr($args[$next++]->data);
                    break;
                case 'L':
                case 'G':
                    $c[$pos] = self::length($kind[1], $buffers);
                    break;
                case 'O':
                    $out = $ffi->new($kind[1] . '[1]');
                    $c[$pos] = $out;
                    break;
                case 'S':
                case 'N':
                    $out = $ffi->new($kind[0] === 'S' ? 'RmStats' . $kind[1] : $kind[1]);
                    $c[$pos] = \FFI::addr($out);
                    break;
                case 'D':
                    $detail = $ffi->new('RmStatsErrorDetail');
                    $c[$pos] = \FFI::addr($detail);
                    break;
            }
        }
        $code = $ffi->$function(...$c);
        if ($detail === null) {
            return self::direct($code);
        }
        if ($code !== 0) {
            throw StatsException::fromDetail($code, $detail);
        }
        return self::finish($tokens, $args, $buffers, $out);
    }

    private static function direct(mixed $value): mixed
    {
        return is_object($value) ? \FFI::string($value) : $value;
    }

    private static function fill(\FFI $ffi, string $type, array $values): \FFI\CData
    {
        $buffer = $ffi->new($type . '[' . max(1, count($values)) . ']');
        $i = 0;
        foreach ($values as $value) {
            $buffer[$i++] = $value;
        }
        return $buffer;
    }

    private static function length(string $positions, array $buffers): int
    {
        $lengths = [];
        foreach (explode('+', $positions) as $pos) {
            $lengths[(int) $pos] = $buffers[(int) $pos][4] ?? 0;
        }
        if (count(array_unique($lengths)) > 1) {
            $names = array_map(static fn (int $pos): string => $buffers[$pos][3], array_keys($lengths));
            throw StatsException::argument(implode(', ', $names), 'the arrays have different lengths');
        }
        return $lengths === [] ? 0 : (int) reset($lengths);
    }

    private static function finish(array $tokens, array &$args, array $buffers, mixed $out): mixed
    {
        $state = null;
        $kept = [];
        $counts = [];
        foreach ($tokens as $token) {
            if (str_starts_with($token, 'N:')) {
                $state = true;
            }
        }
        foreach ($buffers as [$buffer, $index, $writable, $name, $count]) {
            if ($state === true) {
                $kept[$name] = $buffer;
                $counts[$name] = $count;
            } elseif ($writable) {
                $args[$index] = self::read($buffer, $count);
            }
        }
        foreach ($tokens as $token) {
            if (str_starts_with($token, 'O:')) {
                return $out[0];
            }
            if (str_starts_with($token, 'S:')) {
                $class = __NAMESPACE__ . '\\' . substr($token, 2);
                return $class::fromNative($out);
            }
            if (str_starts_with($token, 'N:')) {
                return new State($out, $kept, $counts);
            }
        }
        return null;
    }

    private static function read(\FFI\CData $buffer, int $count): array
    {
        $values = [];
        for ($i = 0; $i < $count; $i++) {
            $values[] = $buffer[$i];
        }
        return $values;
    }
}
