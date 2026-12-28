<?php

declare(strict_types=1);

// Load the classes of the package. The result classes share one file.
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\DescriptiveStats\\';
    if (!str_starts_with($class, $prefix)) {
        return;
    }
    $name = substr($class, strlen($prefix));
    $file = __DIR__ . '/' . $name . '.php';
    if (is_file($file)) {
        require_once $file;
        return;
    }
    require_once __DIR__ . '/Results.php';
});
