<?php

declare(strict_types=1);

// The page: no preparation line, the example runs, and its output is the output on the page.
require __DIR__ . '/support.php';

$root = repo_root();
$page = (string) file_get_contents($root . '/php/README.md');
check(!str_contains($page, 'package: in preparation'), 'the page still says that the package is in preparation');
foreach (['## Complete example', '## Release notes', 'ffi.enable', 'preload', 'path'] as $text) {
    check(str_contains($page, $text), "the page lacks: $text");
}
check(preg_match('/composer require ricemath\//', $page) !== 1, 'the page has a composer require command');
check(preg_match('/(is|are) on (Packagist|Maven Central|NuGet)/i', $page) !== 1, 'the page says the package is on an index');

$part = substr($page, (int) strpos($page, '## Complete example'));
check(preg_match('/```php\n(.*?)```.*?Output:\s*```text\n(.*?)```/s', $part, $m) === 1, 'no example and output on the page');
$directory = $root . '/target/php';
if (!is_dir($directory)) {
    mkdir($directory, 0777, true);
}
$file = $directory . '/example.php';
file_put_contents($file, $m[1]);
$command = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 ' . escapeshellarg($file);
$process = proc_open($command, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, $root);
$stdout = (string) stream_get_contents($pipes[1]);
$stderr = (string) stream_get_contents($pipes[2]);
check(proc_close($process) === 0, "the example failed: $stdout $stderr");
check($stderr === '', "the example wrote to stderr: $stderr");
check(rtrim($stdout) === rtrim($m[2]), "the output differs.\nPage:\n" . $m[2] . "\nGot:\n" . $stdout);
echo "page: the example ran and its output matches\n";
