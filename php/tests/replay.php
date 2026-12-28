<?php

declare(strict_types=1);

// Given the data that the Java tests replay, when each row is called through PHP, then the result
// agrees at the tolerance of the Java test, in double and in float.
require __DIR__ . '/bootstrap.php';

use RiceMath\PlatesShells\{AnnularEdge, Edge, ErrorKind, LevyEdge, Measured, MeasuredPlate, Plate, PlatesException, PlatesShells as P};

const ULP64 = 2.220446049250313e-16;
const ULP32 = 1.1920928955078125e-7;

/** @var array<string, true> $replayed method names that a row called */
$replayed = [];

function camelName(string $name): string
{
    return lcfirst(str_replace('_', '', ucwords($name, '_')));
}

/** Call a method by name and note it. */
function call(string $method, array $args): object
{
    global $replayed;
    $replayed[$method] = true;
    return P::$method(...$args);
}

function component(object $result, int $index): float
{
    $values = array_values(get_object_vars($result));
    $value = $values[$index];
    return $value instanceof \RiceMath\PlatesShells\Output ? $value->value : $value;
}

/** The arguments of a fixture row of cases.tsv, as the Java test builds them. */
function caseArgs(string $name, Edge $edge, array $a, bool $f32): array
{
    $plate = count($a) >= 3 ? new Plate($a[0], $a[1], $a[2]) : null;
    $pair = static fn (int $i): array => [$a[$i], $a[$i + 1]];
    return match ($name) {
        'circular_uniform', 'circular_point' => [$plate, $edge, $a[3], $a[4], $a[5]],
        'annular_uniform', 'annular_inner_load', 'circular_patch' => [$plate, $edge, $a[3], $a[4], $a[5], $a[6]],
        'cylinder_edge' => [$plate, $a[3], [$a[4], $a[5]], $a[6]],
        'spherical_dome_weight', 'spherical_dome_snow', 'conical_roof_weight', 'cone_pressure' => [$a[0], $a[1], $a[2]],
        'sphere_pressure', 'cylinder_pressure' => [$a[0], $a[1]],
        'ellipsoid_pressure', 'torus_pressure' => [$a[0], $a[1], $a[2], $a[3]],
        'levy_simply_supported', 'levy_clamped', 'navier_uniform' => [$plate, $pair(3), $a[5], $pair(6), (int) $a[8]],
        'circular_offcentre' => [$plate, $edge, $a[3], $a[4], $a[5], $pair(6), (int) $a[8]],
        'navier_patch' => [$plate, $pair(3), $a[5], [$a[6], $a[7], $a[8], $a[9]], $pair(10), (int) $a[12]],
        'navier_point' => [$plate, $pair(3), $a[5], $pair(6), $pair(8), (int) $a[10]],
        default => throw new LogicException("unknown fixture function $name"),
    };
}

function replayCases(bool $f32): int
{
    $file = $f32 ? 'cases_f32.tsv' : 'cases.tsv';
    $count = $errors = $routeX = 0;
    foreach (rows(ROOT . '/tests/fixtures/' . $file) as $c) {
        if ($c[0] === 'plate') {
            continue; // Plate rigidity has no C export.
        }
        $a = numbers($c[3]);
        $edge = $c[1] === 'clamped' ? Edge::Clamped : Edge::SimplySupported;
        $id = "$c[0]:$c[1]:$c[2]:$c[4]:" . ($f32 ? 'f32' : 'f64');
        try {
            $result = call(camelName($c[0]) . ($f32 ? 'F32' : ''), caseArgs($c[0], $edge, $a, $f32));
            check($c[5] === '-', "$id expected rejection");
            $got = component($result, (int) $c[4]);
            $expected = number($c[6]);
            $bound = number($c[8]) * ($f32 ? ULP32 : ULP64) * number($c[7]);
            check(is_finite($got) && abs($got - $expected) <= $bound, "$id got=$got expected=$expected bound=$bound");
            if ($c[9] !== '-') {
                $x = number($c[9]);
                check(abs($got - $x) <= $bound + abs($x - $expected), "$id route X");
                $routeX++;
            }
        } catch (PlatesException $error) {
            check($c[5] !== '-', "$id unexpected $error");
            check($error->kind === ErrorKind::InvalidInput, "$id error kind");
            check($error->field === explode(':', $c[5])[1], "$id error field: $error");
            check($error->reason !== '', "$id reason");
            $errors++;
        }
        $count++;
    }
    check($count > 5000 && $errors > 0 && $routeX > 0, 'replay coverage of ' . $file);
    echo 'replay ' . ($f32 ? 'f32' : 'f64') . ": $count rows, $errors errors, $routeX route X\n";
    return $count;
}

function annularEdge(string $s): AnnularEdge
{
    return match ($s) {
        'ss' => AnnularEdge::SimplySupported,
        'clamped' => AnnularEdge::Clamped,
        'guided' => AnnularEdge::Guided,
        default => AnnularEdge::Free,
    };
}

function levyEdge(string $s): LevyEdge
{
    return match ($s) {
        'ss' => LevyEdge::SimplySupported,
        'clamped' => LevyEdge::Clamped,
        default => LevyEdge::Free,
    };
}

function replayAnnular(bool $f32): void
{
    $count = 0;
    foreach (rows(ROOT . '/tests/data/annular_edges' . ($f32 ? '_f32' : '') . '.tsv') as $f) {
        $a = numbers($f[3]);
        $edges = array_map('annularEdge', explode(',', $f[1]));
        $ring = $f[0] === 'annular_ring';
        $args = [new Plate($a[0], $a[1], $a[2]), $edges, $a[3], $a[4], $a[5]];
        if ($ring) {
            $args[] = $a[6];
        }
        $args[] = $a[7];
        $method = ($ring ? 'annularRing' : 'annularUniformEdges') . ($f32 ? 'F32' : '');
        $bound = (float) $f[8] * ($f32 ? ULP32 : ULP64) * (float) $f[7];
        $got = component(call($method, $args), (int) $f[4]);
        check(is_finite($got) && abs($got - (float) $f[6]) <= $bound, "annular $method row $count got=$got");
        $count++;
    }
    check($count > 1000, 'annular reference coverage');
    echo 'expanded annular_edges' . ($f32 ? '_f32' : '') . ": $count rows\n";
}

function replayLevy(): void
{
    $count = 0;
    foreach (rows(ROOT . '/tests/data/levy_edges.tsv') as $f) {
        $a = numbers($f[3]);
        $args = [new Plate($a[0], $a[1], $a[2]), [levyEdge($f[1]), levyEdge($f[2])], [$a[3], $a[4]]];
        $args[] = $f[0] === 'hydrostatic' ? [$a[5], $a[6]] : $a[5];
        if ($f[0] === 'point') {
            $args[] = [$a[6], $a[7]];
        }
        $args[] = [(float) $f[4], (float) $f[5]];
        $args[] = (int) $f[6];
        $got = component(call('levyEdges' . ucfirst($f[0]), $args), (int) $f[7]);
        check(is_finite($got) && abs($got - (float) $f[8]) <= 1e-10 * (float) $f[9], 'levy row ' . implode(' ', $f) . " got=$got");
        $count++;
    }
    check($count > 1000, 'levy reference coverage');
    echo "expanded levy_edges: $count rows\n";
}

function replayOffcentre(): void
{
    $count = 0;
    foreach (rows(ROOT . '/tests/data/circular_offcentre.tsv') as $c) {
        if ($c[0] !== 'circular_offcentre') {
            continue;
        }
        $a = numbers($c[3]);
        $edge = $c[1] === 'clamped' ? Edge::Clamped : Edge::SimplySupported;
        $got = component(call('circularOffcentre', [new Plate($a[0], $a[1], $a[2]), $edge, $a[3], $a[4], $a[5], [$a[6], $a[7]], (int) $a[8]]), (int) $c[4]);
        check(abs($got - number($c[6])) <= number($c[8]) * ULP64 * number($c[7]), 'offcentre ' . implode(' ', $c));
        $count++;
    }
    check($count > 0, 'offcentre rows');
    echo "offcentre: $count rows\n";
}

function close(float $got, float $want): bool
{
    return abs($got - $want) <= 1e-9 * max(abs($want), 1e-12) + 1e-300;
}

/** Plate functions take a plate and an edge; the others only numbers. */
function uncertainSetup(string $fn, Edge $edge, array $v, array $s): array
{
    $hasPlate = in_array($fn, ['circular_uniform', 'circular_point', 'circular_patch', 'annular_uniform', 'annular_inner_load'], true);
    $m = array_map(static fn (float $x, float $d): Measured => new Measured($x, $d), $v, $s);
    if (!$hasPlate) {
        return [$m, $v, []];
    }
    $plate = [new Plate($v[0], $v[1], $v[2])];
    return [[new MeasuredPlate($m[0], $m[1], $m[2]), $edge, ...array_slice($m, 3)], [$plate[0], $edge, ...array_slice($v, 3)], [$edge]];
}

function replayUncertain(): void
{
    $rows = 0;
    foreach (rows(ROOT . '/tests/data/uncertain_reference.tsv') as $c) {
        if ($c[0] === 'plate') {
            continue;
        }
        $edge = $c[1] === 'clamped' ? Edge::Clamped : Edge::SimplySupported;
        $v = numbers($c[2]);
        $s = numbers($c[3]);
        $index = (int) $c[4];
        [$measured, $plain, $lead] = uncertainSetup($c[0], $edge, $v, $s);
        $name = camelName($c[0]);
        $out = array_values(get_object_vars(call($name . 'Measured', $measured)))[$index];
        $same = component(call($name, $plain), $index);
        check(pack('e', $out->value) === pack('e', $same), "$c[0] value bits");
        check(close($out->value, (float) $c[5]), "$c[0] value");
        check(close($out->stdDev, (float) $c[7]), "$c[0] std_dev");
        $prop = call($name . 'Propagate', [...$lead, $v, $s]);
        $g = numbers($c[6]);
        check(count($g) === count($prop->gradient[$index]), "$c[0] gradient length");
        foreach ($g as $i => $want) {
            $got = $prop->gradient[$index][$i];
            check(close($got, $want) || abs($got - $want) < 1e-12, "$c[0] gradient $i");
        }
        check(close($prop->stdDevs[$index], (float) $c[7]), "$c[0] propagated std_dev");
        $rows++;
    }
    check($rows > 50, "uncertain rows replayed: $rows");
    echo "uncertain reference: $rows rows\n";
}

replayCases(false);
replayCases(true);
replayAnnular(false);
replayAnnular(true);
replayLevy();
replayOffcentre();
replayUncertain();

// A function with no replay data is named here with the reason. It is not a failure.
$wrapper = (string) file_get_contents(dirname(__DIR__) . '/src/PlatesShells.php');
preg_match_all('/public static function (\w+)\(/', $wrapper, $m);
$reasons = [
    'F32' => 'no table of f32 rows for this form; the f64 call is replayed',
    'Measured' => 'the uncertain reference table has no row for this function',
    'Propagate' => 'the uncertain reference table has no row for this function',
];
$none = [];
foreach ($m[1] as $method) {
    if (isset($replayed[$method])) {
        continue;
    }
    $reason = 'no replay data; the errors test calls it';
    foreach ($reasons as $suffix => $text) {
        if (str_ends_with($method, $suffix)) {
            $reason = $text;
        }
    }
    $none[] = $method;
    echo "no replay data: $method: $reason\n";
}
check(count($none) < count($m[1]), 'nothing was replayed');
echo "replay: pass\n";
