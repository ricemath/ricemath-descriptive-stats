<?php

declare(strict_types=1);

// Errors: the kind, the field and the reason; the process goes on after an error.
require __DIR__ . '/support.php';

use RiceMath\DescriptiveStats\ErrorKind;
use RiceMath\DescriptiveStats\Stats;
use RiceMath\DescriptiveStats\StatsException;

try {
    Stats::mean([NAN]);
    check(false, 'NaN accepted');
} catch (StatsException $error) {
    check($error->kind === ErrorKind::InvalidInput, 'kind of NaN input');
    check($error->field === 'data', 'field of NaN input: ' . $error->field);
    check($error->reason !== '' && str_contains($error->getMessage(), $error->reason), 'reason');
    check($error->set === 0, 'set bits of NaN input');
}
try {
    $order = [];
    $ranks = [0.0, 0.0];
    Stats::rank([2.0, 1.0], 0, $order, $ranks);
    check(false, 'short order accepted');
} catch (StatsException $error) {
    check($error->field === 'order' && $error->reason !== '', 'detail of a short buffer');
}
try {
    Stats::pearsonTest([1.0, 2.0, 3.0], [1.0, 2.0], 0);
    check(false, 'unequal lengths accepted');
} catch (StatsException $error) {
    check($error->kind === ErrorKind::InvalidInput, 'kind of unequal lengths');
}
try {
    Stats::keptSteps();
} catch (Error $error) {
    check(true, 'a call that does not exist is a PHP error');
}

$data = [3.0, 1.0, 2.0];
Stats::sortValues($data);
check($data === [1.0, 2.0, 3.0], 'sort writes back');
$order = [0, 0, 0, 99];
$ranks = [0.0, 0.0, 0.0, 99.0];
Stats::rank([3.0, 1.0, 2.0], 0, $order, $ranks);
check($order === [1, 2, 0, 99] && $ranks === [3.0, 1.0, 2.0, 99.0], 'rank writes back');
check(Stats::mean([1.0, 2.0, 3.0]) === 2.0, 'the process goes on after an error');
check(Stats::errorKind(1) === ErrorKind::InvalidInput->value, 'error kind helper');
check(Stats::errorKindName(1) !== '' && Stats::version() !== '', 'fixed helpers');

// The kinds of the enum are the constants of the C header.
$header = (string) file_get_contents(repo_root() . '/capi/include/ricemath_descriptive_stats.h');
preg_match_all('/#define RM_STATS_(INVALID_INPUT|NO_VALUE|NULL_POINTER|PANIC|UNKNOWN_ERROR) (\d+)/', $header, $m);
check(count($m[1]) === 5, 'five error kinds in the header');
foreach ($m[1] as $i => $label) {
    $kind = ErrorKind::from((int) $m[2][$i]);
    check($kind->label() === $label, "enum label $label");
}
echo "errors: ok\n";
