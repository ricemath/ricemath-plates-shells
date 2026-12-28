<?php

declare(strict_types=1);

// Given bad input, when a call runs, then the exception has the kind and the fields of the C error detail.
require __DIR__ . '/bootstrap.php';

use RiceMath\PlatesShells\{Edge, ErrorKind, LevyEdge, Measured, MeasuredPlate, Plate, PlatesException, PlatesShells as P};

function expectError(callable $call, ErrorKind $kind, ?string $field, string $what): PlatesException
{
    try {
        $call();
    } catch (PlatesException $error) {
        check($error->kind === $kind, "$what: kind {$error->kind->name}");
        check($field === null || $error->field === $field, "$what: field '{$error->field}'");
        return $error;
    }
    check(false, "$what: no exception");
    exit(1);
}

$error = expectError(static fn () => P::spherePressure(1.0, -1.0), ErrorKind::InvalidInput, 'radius', 'radius');
check($error->reason !== '' && str_contains($error->getMessage(), 'InvalidInput'), 'message and reason');
check($error->position === 1, 'position of the faulty argument is ' . $error->position);
expectError(static fn () => P::spherePressureF32(1.0, -1.0), ErrorKind::InvalidInput, 'radius', 'f32 radius');

foreach ([0, 1, 3] as $length) {
    try {
        P::navierUniform(new Plate(210e9, .01, .3), array_fill(0, $length, 1.0), 1.0, [0.0, 0.0], 1);
        check(false, 'array length accepted');
    } catch (InvalidArgumentException) {
        // The length is checked before C reads the memory.
    }
}
try {
    P::annularUniformEdges(new Plate(12, 1, .3), [\RiceMath\PlatesShells\AnnularEdge::Clamped], 1.0, .2, 1.0, .5);
    check(false, 'edge length accepted');
} catch (InvalidArgumentException) {
}

$plate = new Plate(12, 1, .3);
$le = [LevyEdge::Clamped, LevyEdge::Free];
expectError(static fn () => P::levyEdgesUniform($plate, $le, [2.0, 3.0], 1.0, [1.0, 0.0], 0), ErrorKind::InvalidInput, null, 'terms 0');
expectError(static fn () => P::circularOffcentre($plate, Edge::Clamped, 1.0, 1.0, 0.5, [0.5, 1.0], 0), ErrorKind::InvalidInput, 'terms', 'offcentre terms');

foreach ([-1.0, INF, NAN] as $bad) {
    expectError(static fn () => new Measured(1.0, $bad), ErrorKind::BadStdDev, 'std_dev', 'bad std_dev');
}
$exact = new MeasuredPlate(Measured::exact(12.0), Measured::exact(1.0), Measured::exact(0.3));
expectError(
    static fn () => P::circularUniformMeasured($exact, Edge::Clamped, Measured::exact(2.0), Measured::exact(3.0), Measured::exact(3.0)),
    ErrorKind::InvalidInput,
    null,
    'nominal outside the range'
);
$near = P::circularUniformMeasured($exact, Edge::Clamped, Measured::exact(2.0), Measured::exact(3.0), new Measured(1.99, 0.01));
check($near->w->warning() !== null && str_contains((string) $near->w->warning(), 'near_limit') && $near->w->isAvailable(), 'near limit warning');
check($near->w->stdDev > 0.0, 'near limit gives a result');
$flat = P::circularUniformMeasured($exact, Edge::Clamped, Measured::exact(2.0), Measured::exact(3.0), Measured::exact(0.7));
check($flat->w->stdDev === 0.0 && $flat->w->warning() === null, 'exact inputs give std dev 0');
expectError(
    static fn () => P::circularUniformPropagate(Edge::Clamped, [12, 1, 0.3, 2, 3, 0.7], array_fill(0, 6, 0.0), [[1.0]]),
    ErrorKind::BadCorrelation,
    null,
    'bad correlation'
);

// Error helpers of the C library.
check(P::errorKind(257) === 1 && P::errorKindName(257) === 'invalid_input', 'error helpers');
check(P::errorKind(255) === 255 && P::errorKindName(255) === 'unknown', 'unknown kind');
check(P::version() !== '', 'version');
check(P::noteText(0) !== '' || P::noteText(0) === '', 'note text call');

// Series with a callback: the sums, the failure of the callback, a native error.
$st = P::seriesSumSt(static fn (int $k): float => 2.0 ** -$k, 200, 1e-12);
check(abs($st->sum - 2.0) < 1e-11, 'series ST');
$ai = P::seriesSumAitken(static fn (int $k): float => 2.0 ** -$k, 200, 1e-12);
check(abs($ai->sum - 2.0) < 1e-12 && $ai->terms >= 3, 'series Aitken');
foreach ([false, true] as $aitken) {
    $calls = 0;
    $sentinel = new LogicException('callback failed');
    $term = static function (int $k) use (&$calls, $sentinel): float {
        $calls++;
        throw $sentinel;
    };
    try {
        $aitken ? P::seriesSumAitken($term, 20, 1e-8) : P::seriesSumSt($term, 20, 1e-8);
        check(false, 'callback exception lost');
    } catch (LogicException $caught) {
        check($caught === $sentinel && $calls === 1, 'callback identity and immediate stop');
    }
    expectError(
        static fn () => $aitken ? P::seriesSumAitken(static fn (int $k): float => 1.0, 2, 1e-12) : P::seriesSumSt(static fn (int $k): float => 1.0, 2, 1e-12),
        ErrorKind::InvalidInput,
        null,
        'series native error'
    );
}
check(P::spherePressure(2.0, 3.0)->nMeridian === 3.0, 'the process continues after an error');

// Levy f32 against f64.
$d = P::levyEdgesUniform($plate, $le, [2.0, 3.0], 1.0, [1.0, 0.0], 41)->w;
$f = P::levyEdgesUniformF32($plate, $le, [2.0, 3.0], 1.0, [1.0, 0.0], 41)->w;
check(abs($d - $f) <= 1e-4 * abs($d), 'f32 Levy agrees with f64');
echo "errors: pass\n";
