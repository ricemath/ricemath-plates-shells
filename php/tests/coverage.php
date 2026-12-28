<?php

declare(strict_types=1);

// Given the C headers, when this test runs, then each C function has a call in the wrapper, a line in
// not-in-this-package.tsv, and its method name on the page.
require __DIR__ . '/bootstrap.php';

$headers = '';
foreach (['ricemath_platesshells.h', 'ricemath_platesshells_uncertain.h'] as $file) {
    $headers .= (string) file_get_contents(ROOT . '/capi/include/' . $file);
}
$headers = (string) preg_replace('~/\*.*?\*/~s', '', $headers);
preg_match_all('/^(?:int32_t|const char \*)\s*rm_platesshells_(\w+)\(/m', $headers, $found);
$names = $found[1];
check($names !== [], 'no function found in the C headers');

$wrapper = (string) file_get_contents(dirname(__DIR__) . '/src/PlatesShells.php');
$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
$skipped = [];
foreach (rows(dirname(__DIR__) . '/not-in-this-package.tsv') as $row) {
    check(count($row) === 2 && $row[1] !== '', 'not-in-this-package.tsv needs a reason: ' . implode(' ', $row));
    $skipped[$row[0]] = $row[1];
}

// Map each C function to its method: the method that holds the call.
$methods = [];
preg_match_all('/public static function (\w+)\(.*?\$ffi->rm_platesshells_(\w+)\(/s', $wrapper, $m, PREG_SET_ORDER);
foreach ($m as $hit) {
    $methods[$hit[2]] = $hit[1];
}
$covered = 0;
foreach ($names as $name) {
    if (isset($skipped[$name])) {
        echo "not in this package: $name: {$skipped[$name]}\n";
        continue;
    }
    check(isset($methods[$name]), "C function without a wrapper call and without a line in not-in-this-package.tsv: $name");
    check(str_contains($page, '`' . $methods[$name] . '`'), "the page has no line for {$methods[$name]} ($name)");
    $covered++;
}
foreach (array_keys($skipped) as $name) {
    check(in_array($name, $names, true), "not-in-this-package.tsv names a function that is not in the headers: $name");
}
check($covered > 0, 'no function covered');
echo "coverage: $covered C functions have a call and a line on the page, " . count($skipped) . " are listed as not in the package\n";
