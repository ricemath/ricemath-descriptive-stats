<?php

declare(strict_types=1);

// The loader tries the variable RICEMATH_DESCRIPTIVE_STATS_LIB, then php/lib/, then the system search.
require __DIR__ . '/support.php';

use RiceMath\DescriptiveStats\Library;

/** Run a PHP program with the given library variable; return the output and the exit code. */
function child(string $code, ?string $library): array
{
    $env = $library === null ? [] : ['RICEMATH_DESCRIPTIVE_STATS_LIB' => $library];
    $program = 'require ' . var_export(dirname(__DIR__) . '/src/autoload.php', true) . ';' . $code;
    $command = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -r ' . escapeshellarg($program) . ' 2>&1';
    $process = proc_open($command, [1 => ['pipe', 'w']], $pipes, null, $env + ['PATH' => (string) getenv('PATH')]);
    $output = stream_get_contents($pipes[1]);
    fclose($pipes[1]);
    return [(string) $output, proc_close($process)];
}

$real = getenv('RICEMATH_DESCRIPTIVE_STATS_LIB');
check(is_string($real) && is_file($real), 'the gate sets RICEMATH_DESCRIPTIVE_STATS_LIB to the built library');

// Order of the candidates.
$list = Library::candidates();
check($list[0] === $real, 'the variable is the first candidate');
check(str_contains($list[1], '/lib/') && str_starts_with($list[1], dirname(__DIR__)), 'php/lib/ is the second');
check(!str_contains($list[2], '/'), 'the system search is the third');

// A good variable loads the library.
[$output, $code] = child('echo RiceMath\DescriptiveStats\Stats::version();', $real);
check($code === 0 && $output !== '', "the variable loads the library: $output");

// A wrong variable: the next candidates are tried; when none loads, the message names what was tried.
$bad = '/nonexistent/ricemath-test/libnone.so';
[$output, $code] = child(
    'try { echo RiceMath\DescriptiveStats\Stats::version(); } '
    . 'catch (RiceMath\DescriptiveStats\StatsException $e) { echo $e->getMessage(); }',
    $bad,
);
check($code === 0, "the child ends without a PHP error: $output");
$loaded = preg_match('/^\d+\.\d+/', $output) === 1;
if (!$loaded) {
    foreach ([$bad, '/lib/', 'ricemath_descriptive_stats_capi'] as $part) {
        check(str_contains($output, $part), "the message names $part: $output");
    }
}
printf("loader: ok (the wrong variable %s)\n", $loaded ? 'fell back to the next candidate' : 'gave a message that names the tries');
