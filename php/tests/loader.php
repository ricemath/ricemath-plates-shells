<?php

declare(strict_types=1);

// Given the loader order (environment variable, php/lib, system search), when a new PHP process
// starts, then the first place that works is used, and a failure names each place tried.
require __DIR__ . '/bootstrap.php';

$library = getenv('RICEMATH_PLATES_SHELLS_LIB');
check($library !== false && is_file($library), 'RICEMATH_PLATES_SHELLS_LIB must name the built library');
$library = (string) realpath($library);
$bundled = dirname(__DIR__) . '/lib/' . basename($library);
$code = 'require ' . var_export(dirname(__DIR__) . '/src/autoload.php', true)
    . '; try { echo RiceMath\PlatesShells\PlatesShells::spherePressure(2.0, 3.0)->nHoop, "\n"; }'
    . ' catch (RiceMath\PlatesShells\PlatesException $e) { echo "ERROR: ", $e->getMessage(), "\n"; exit(3); }';

/** Run a fresh PHP process with the given environment; return the exit code and the output. */
function child(string $code, array $env): array
{
    $base = ['PATH' => (string) getenv('PATH'), 'HOME' => (string) getenv('HOME')];
    $command = [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=E_ALL', '-r', $code];
    $process = proc_open($command, [1 => ['pipe', 'w'], 2 => ['redirect', 1]], $pipes, null, $base + $env);
    check(is_resource($process), 'cannot start php');
    $output = (string) stream_get_contents($pipes[1]);
    return [proc_close($process), $output];
}

check(!file_exists($bundled), 'php/lib has a library before the test: ' . $bundled);

// 1. The environment variable.
[$status, $output] = child($code, ['RICEMATH_PLATES_SHELLS_LIB' => $library]);
check($status === 0 && trim($output) === '3', "environment variable: $output");

// 2. A wrong variable is skipped, php/lib/ is used next.
check(copy($library, $bundled), 'cannot copy the library to php/lib');
try {
    [$status, $output] = child($code, ['RICEMATH_PLATES_SHELLS_LIB' => '/nonexistent/lib.so']);
    check($status === 0 && trim($output) === '3', "php/lib: $output");
} finally {
    unlink($bundled);
}

// 3. The system search finds the library through the library path.
[$status, $output] = child($code, ['LD_LIBRARY_PATH' => dirname($library), 'DYLD_LIBRARY_PATH' => dirname($library)]);
check($status === 0 && trim($output) === '3', "system search: $output");

// 4. Nothing works: the message names each place tried.
[$status, $output] = child($code, ['RICEMATH_PLATES_SHELLS_LIB' => '/nonexistent/lib.so']);
check($status === 3 && str_contains($output, '/nonexistent/lib.so'), "failure names the variable: $output");
check(str_contains($output, '/lib/' . basename($library)) && str_contains($output, 'tried'), "failure names php/lib: $output");
echo "loader: pass\n";
