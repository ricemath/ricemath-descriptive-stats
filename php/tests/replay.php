<?php

declare(strict_types=1);

// Replay the reference rows that the Java tests replay, with the tolerances of the Java tests.
require __DIR__ . '/support.php';

use RiceMath\DescriptiveStats\ErrorKind;
use RiceMath\DescriptiveStats\Stats;
use RiceMath\DescriptiveStats\StatsException;

/** Read the data rows of a tab separated file; the first row is the header and is dropped. */
function rows(string $path): array
{
    $rows = [];
    foreach (file($path, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if (trim($line) !== '' && $line[0] !== '#') {
            $rows[] = explode("\t", $line);
        }
    }
    return array_slice($rows, 1);
}

/** Read a number of a reference file, with nan, inf and -inf. */
function number(string $value): float
{
    return match (strtolower($value)) {
        'nan' => NAN,
        'inf', '+inf' => INF,
        '-inf' => -INF,
        default => (float) $value,
    };
}

/** Return true when the actual value is the expected value or within the bound. */
function near(float $actual, float $expected, float $bound): bool
{
    return $actual === $expected || (is_nan($actual) && is_nan($expected))
        || abs($actual - $expected) <= $bound;
}

/** Read the named samples. */
function samples(string $fixtures): array
{
    $samples = ['empty' => []];
    foreach (rows($fixtures . '/samples.tsv') as $row) {
        $samples[$row[0]][] = number($row[2]);
    }
    return $samples;
}

/** Build the arguments of one row from the parameters of the PHP call. */
function arguments(ReflectionMethod $method, array $row, array $samples, array &$buffers, ?int &$vector): array
{
    $slices = [];
    $variant = explode('/', $row[1]);
    if ($variant[0] !== '-') {
        foreach (explode('+', $variant[0]) as $name) {
            $slices[] = $samples[$name];
        }
    }
    $size = array_sum(array_map('count', $slices));
    $options = [];
    for ($i = 2; $i < 7; $i++) {
        if ($row[$i] !== '-') {
            $options[] = number($row[$i]);
        }
    }
    $args = [];
    foreach ($method->getParameters() as $i => $param) {
        $name = $param->getName();
        $type = (string) $param->getType();
        if ($name === 'table') {
            $args[$i] = array_map('intval', array_splice($options, 0, 4));
        } elseif ($name === 'order') {
            $buffers[$i] = array_fill(0, $size, 0);
            $args[$i] = &$buffers[$i];
        } elseif ($name === 'scratch' || $name === 'out') {
            $length = $name === 'out' ? $size : $size * $size + 3 * $size + 8;
            $buffers[$i] = array_fill(0, $length, 0.0);
            $args[$i] = &$buffers[$i];
            $vector = $name === 'out' ? $i : $vector;
        } elseif ($type === 'array') {
            $buffers[$i] = array_shift($slices);
            $args[$i] = &$buffers[$i];
            $vector = $method->getName() === 'sortValues' || $method->getName() === 'sortValuesF32' ? $i : $vector;
        } elseif ($type === 'int') {
            $args[$i] = (int) array_shift($options) - ($name === 'kind' ? 1 : 0);
        } else {
            $args[$i] = (float) array_shift($options);
        }
    }
    check($options === [] && $slices === [], 'unused inputs in row ' . implode(' ', $row));
    return $args;
}

/** Return the label of an error as the reference files write it. */
function expected_error(StatsException $error): string
{
    return match ($error->kind) {
        ErrorKind::InvalidInput => 'InvalidInput:' . $error->field,
        ErrorKind::NoValue => 'NoValue',
        default => 'other',
    };
}

/** Replay one file of rows; return the names of the functions that it replayed. */
function replay(string $fixtures, bool $float, array $samples): array
{
    $file = $float ? 'values_f32.tsv' : 'values.tsv';
    $done = [];
    $count = 0;
    foreach (rows($fixtures . '/' . $file) as $row) {
        $name = camel($row[0]) . ($float ? 'F32' : '');
        check(method_exists(Stats::class, $name), "$file: no PHP call $name");
        $method = new ReflectionMethod(Stats::class, $name);
        $buffers = [];
        $vector = null;
        $args = arguments($method, $row, $samples, $buffers, $vector);
        $at = $file . ': ' . implode(' ', $row);
        $variant = explode('/', $row[1]);
        try {
            $result = $method->invokeArgs(null, $args);
            check($row[7] === '-', "$at expected an error");
            $actual = match (true) {
                $vector !== null => (float) $buffers[$vector][(int) $variant[1]],
                is_int($result) || is_float($result) => (float) $result,
                default => (float) $result->{camel($variant[1])},
            };
            $oracle = number($row[8]);
            $bound = number($row[11]) * 2.0 ** ($float ? -23 : -52) * number($row[10]);
            check(near($actual, $oracle, $bound), "$at got $actual bound $bound");
            if ($row[12] !== '-') {
                $other = number($row[12]);
                check(near($actual, $other, $bound + abs($other - $oracle)), "$at route X");
            }
        } catch (StatsException $error) {
            check($row[7] === expected_error($error), "$at got " . $error->getMessage());
            check($error->reason !== '', "$at missing reason");
        }
        $done[$row[0] . ($float ? '_f32' : '')] = true;
        $count++;
    }
    check($count > 3000, "$file: too few rows ($count)");
    printf("%s: %d rows within bounds\n", $file, $count);
    return array_keys($done);
}

/** Read a comma separated list of numbers of the regression file. */
function numbers(string $text): array
{
    return $text === '-' ? [] : array_map('number', explode(',', $text));
}

/** Replay the line fits of tests/data/regression.tsv. */
function regression(string $root): array
{
    $done = [];
    $count = 0;
    foreach (file($root . '/tests/data/regression.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if (trim($line) === '' || $line[0] === '#') {
            continue;
        }
        $f = explode("\t", $line);
        $x = numbers($f[1]);
        $y = numbers($f[2]);
        $aux = numbers($f[3] ?? '-');
        try {
            $result = match ($f[0]) {
                'linear_fit' => Stats::linearFit($x, $y),
                'linear_fit_origin' => Stats::linearFitOrigin($x, $y),
                'linear_fit_weighted' => Stats::linearFitWeighted($x, $y, $aux),
                'linear_band' => Stats::linearBand($x, $y, $aux[0], $aux[1]),
                default => null,
            };
        } catch (StatsException $error) {
            check($f[4] === expected_error($error), 'regression error ' . $f[0] . ' ' . $error->getMessage());
            $count++;
            continue;
        }
        if ($result === null) {
            continue;
        }
        check($f[4] === '-', 'regression expected an error ' . $f[0]);
        foreach (explode(';', $f[5]) as $item) {
            $q = explode(':', $item);
            $bound = number($q[3]) * 2.0 ** -52 * number($q[2]);
            $actual = (float) $result->{camel($q[0])};
            check(abs($actual - number($q[1])) <= $bound, $f[0] . ' ' . $q[0] . " got $actual");
        }
        $done[$f[0]] = true;
        $count++;
    }
    check($count > 20, 'too few regression rows');
    printf("regression.tsv: %d rows within bounds\n", $count);
    return array_keys($done);
}

$root = repo_root();
$fixtures = $root . '/tests/fixtures';
$samples = samples($fixtures);
$replayed = array_merge(replay($fixtures, false, $samples), replay($fixtures, true, $samples), regression($root));

preg_match_all('/\b(?:rm_stats_)(\w+)\s*\(/', (string) file_get_contents($root . '/capi/include/ricemath_descriptive_stats.h'), $found);
$without = array_diff(array_unique($found[1]), $replayed);
foreach ($without as $name) {
    echo "no replay data: $name: the reference files of the Java tests have no row for it\n";
}
printf("replay: ok (%d functions replayed, %d without replay data)\n", count($replayed), count($without));
