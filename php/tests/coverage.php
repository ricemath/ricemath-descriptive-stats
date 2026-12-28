<?php

declare(strict_types=1);

// Each function of the C headers needs a PHP call or a line in php/not-in-this-package.tsv.
require __DIR__ . '/support.php';

use RiceMath\DescriptiveStats\Stats;

$root = repo_root();
$names = [];
foreach (glob($root . '/capi/include/*.h') ?: [] as $header) {
    preg_match_all('/\b(rm_stats_\w+)\s*\(/', (string) file_get_contents($header), $found);
    $names = array_merge($names, $found[1]);
}
$names = array_values(array_unique($names));
check($names !== [], 'no function name found in the C headers');

$excused = [];
foreach (file(__DIR__ . '/../not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if ($line === '' || $line[0] === '#') {
        continue;
    }
    $cells = explode("\t", $line);
    check(count($cells) === 2 && trim($cells[1]) !== '', "bad line in not-in-this-package.tsv: $line");
    $excused[$cells[0]] = $cells[1];
}

$missing = [];
foreach ($names as $name) {
    $method = camel(substr($name, strlen('rm_stats_')));
    if (!method_exists(Stats::class, $method) && !isset($excused[$name])) {
        $missing[] = $name;
    }
}
foreach (array_keys($excused) as $name) {
    check(in_array($name, $names, true), "not-in-this-package.tsv names an unknown function: $name");
}
check($missing === [], 'no PHP call and no reason for: ' . implode(', ', $missing));

// The page has one table line for each function.
$page = (string) file_get_contents(__DIR__ . '/../README.md');
foreach ($names as $name) {
    check(str_contains($page, '`' . $name . '`'), "the page has no line for $name");
}
printf("coverage: %d functions, %d with a reason\n", count($names), count($excused));
