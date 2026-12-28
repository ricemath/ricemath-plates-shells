<?php

declare(strict_types=1);

// Given the examples of php/README.md, when each one runs, then its output is the text under it.
require __DIR__ . '/bootstrap.php';

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
check(!str_contains($page, 'package: in preparation'), 'the page still says in preparation');
check(preg_match_all('/```php\n(.*?)```/s', $page, $sources) >= 2, 'the page needs a complete example and an error example');
preg_match_all('/Output:\n\n```text\n(.*?)```/s', $page, $outputs);
check(count($sources[1]) === count($outputs[1]), 'each example needs an Output block');

$library = getenv('RICEMATH_PLATES_SHELLS_LIB');
check($library !== false && $library !== '', 'RICEMATH_PLATES_SHELLS_LIB is not set');
$folder = ROOT . '/target/php';
if (!is_dir($folder)) {
    mkdir($folder, 0777, true);
}
$autoload = (string) realpath(dirname(__DIR__) . '/src/autoload.php');
foreach ($sources[1] as $i => $source) {
    // The page uses the Composer file; the test uses the autoload file of the checkout.
    $needle = "require 'vendor/autoload.php';";
    check(str_contains($source, $needle), "example $i has no `$needle` line");
    $file = $folder . "/example-$i.php";
    file_put_contents($file, str_replace($needle, 'require ' . var_export($autoload, true) . ';', $source));
    $command = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=E_ALL ' . escapeshellarg($file) . ' 2>&1';
    $result = shell_exec($command);
    check($result === $outputs[1][$i], "example $i output differs:\n" . var_export($result, true) . "\nexpected:\n" . var_export($outputs[1][$i], true));
}
echo 'page: ' . count($sources[1]) . " examples pass\n";
