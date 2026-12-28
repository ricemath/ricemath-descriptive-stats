<?php

declare(strict_types=1);

// Shared helpers of the plain PHP tests: a check function and a failure counter.
error_reporting(E_ALL);
set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    fwrite(STDERR, "PHP message: $message in $file:$line\n");
    exit(1);
});

require_once dirname(__DIR__) . '/src/autoload.php';

/** Stop the test with exit code 1 when the condition is false. */
function check(bool $condition, string $message): void
{
    if (!$condition) {
        fwrite(STDERR, "FAIL: $message\n");
        exit(1);
    }
}

/** Return the root of the repository. */
function repo_root(): string
{
    return dirname(__DIR__, 2);
}

/** Return the camelCase name of a snake_case name. */
function camel(string $name): string
{
    $parts = explode('_', $name);
    return $parts[0] . implode('', array_map('ucfirst', array_slice($parts, 1)));
}
