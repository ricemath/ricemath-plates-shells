<?php

declare(strict_types=1);

// Shared set-up of the test programs: E_ALL, each message is a failure, a check helper, the table reader.
error_reporting(E_ALL);
ini_set('display_errors', '1');
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    throw new ErrorException($text, 0, $no, $file, $line);
});

require_once dirname(__DIR__) . '/src/autoload.php';

const ROOT = __DIR__ . '/../..';

/** Stop the program with exit code 1 when the condition is false. */
function check(bool $ok, string $message): void
{
    if (!$ok) {
        fwrite(STDERR, 'FAIL: ' . $message . "\n");
        exit(1);
    }
}

/** A number of a table: nan, inf and -inf are accepted. */
function number(string $text): float
{
    return match (strtolower($text)) {
        'nan' => NAN,
        'inf' => INF,
        '-inf' => -INF,
        default => (float) $text,
    };
}

/** @return list<list<string>> the rows of a tab table, without comment and header lines */
function rows(string $path, string $header = 'function'): array
{
    $lines = file($path, FILE_IGNORE_NEW_LINES);
    check($lines !== false, 'cannot read ' . $path);
    $out = [];
    foreach ($lines as $line) {
        if ($line === '' || $line[0] === '#' || str_starts_with($line, $header . "\t")) {
            continue;
        }
        $out[] = explode("\t", $line);
    }
    return $out;
}

/** @return list<float> */
function numbers(string $text): array
{
    return array_map('number', explode(',', $text));
}
