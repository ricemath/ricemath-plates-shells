<?php

declare(strict_types=1);

namespace RiceMath\PlatesShells;

use FFI;
use FFI\CData;
use FFI\Exception as FfiException;
use InvalidArgumentException;

/** Loads the C library and moves data between PHP and C. */
final class Native
{
    public const ENV = 'RICEMATH_PLATES_SHELLS_LIB';

    private static ?FFI $ffi = null;

    /** The FFI object. It is made one time. */
    public static function ffi(): FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        $declarations = file_get_contents(__DIR__ . '/declarations.h');
        if ($declarations === false) {
            throw new PlatesException(ErrorKind::LibraryNotLoaded, '', 'declarations.h is not readable');
        }
        $tried = [];
        foreach (self::candidates() as $candidate) {
            try {
                self::$ffi = FFI::cdef($declarations, $candidate);
                return self::$ffi;
            } catch (FfiException $error) {
                $tried[] = $candidate . ' (' . $error->getMessage() . ')';
            }
        }
        throw new PlatesException(
            ErrorKind::LibraryNotLoaded,
            '',
            'the C library was not loaded; tried: ' . implode('; ', $tried),
        );
    }

    /** @return list<string> the places to try, in order */
    public static function candidates(): array
    {
        $name = match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_plates_shells_capi.dylib',
            'Windows' => 'ricemath_plates_shells_capi.dll',
            default => 'libricemath_plates_shells_capi.so',
        };
        $out = [];
        $env = getenv(self::ENV);
        if ($env !== false && $env !== '') {
            $out[] = $env;
        }
        $bundled = dirname(__DIR__) . '/lib/' . $name;
        if (is_file($bundled)) {
            $out[] = $bundled;
        } else {
            $out[] = $bundled . ' (absent)';
        }
        $out[] = $name;
        return array_values(array_filter($out, static fn (string $c): bool => !str_ends_with($c, ' (absent)')))
            ?: [$name];
    }

    /** The names tried, for a message, including a file that is absent. */
    public static function describe(): string
    {
        return implode(', ', self::candidates());
    }

    public static function detail(FFI $ffi): CData
    {
        return $ffi->new('RmPlatesshellsErrorDetail');
    }

    /** Throw the exception for a code that is not 0. */
    public static function check(int $code, CData $detail): void
    {
        if ($code === 0) {
            return;
        }
        $kind = ErrorKind::tryFrom($code & 255) ?? ErrorKind::UnknownError;
        throw new PlatesException(
            $kind,
            FFI::string($detail->field),
            FFI::string($detail->reason),
            ($code >> 8) - 1,
            $detail->code,
            $detail->set,
            $detail->expected,
            $detail->found,
            $detail->index,
            $detail->expected_value,
            $detail->found_value,
        );
    }

    public static function plate(FFI $ffi, Plate $plate, string $type): CData
    {
        $c = $ffi->new($type);
        $c->e = $plate->e;
        $c->h = $plate->h;
        $c->nu = $plate->nu;
        return $c;
    }

    public static function measured(FFI $ffi, Measured $m, string $type): CData
    {
        $c = $ffi->new($type);
        $c->value = $m->value;
        $c->std_dev = $m->stdDev;
        return $c;
    }

    public static function mplate(FFI $ffi, MeasuredPlate $plate, string $type): CData
    {
        $suffix = str_ends_with($type, '_f32') ? '_f32' : '';
        $c = $ffi->new($type);
        foreach (['e', 'h', 'nu'] as $field) {
            $c->$field = self::measured($ffi, $plate->$field, 'rm_measured' . $suffix);
        }
        return $c;
    }

    /**
     * @param array<int|string, int|float> $values
     */
    public static function floats(FFI $ffi, string $type, array $values, int $length, string $name): CData
    {
        if (count($values) !== $length) {
            throw new InvalidArgumentException(
                $name . ' must have exactly ' . $length . ' numbers, it has ' . count($values)
            );
        }
        $c = $ffi->new($type . '[' . $length . ']');
        $i = 0;
        foreach ($values as $value) {
            $c[$i++] = (float) $value;
        }
        return $c;
    }

    /**
     * @param array<int|string, mixed> $edges
     * @param class-string<\BackedEnum> $class
     */
    public static function edges(FFI $ffi, array $edges, string $class): CData
    {
        if (count($edges) !== 2) {
            throw new InvalidArgumentException('edges must have exactly 2 items, it has ' . count($edges));
        }
        $c = $ffi->new('int32_t[2]');
        $i = 0;
        foreach ($edges as $edge) {
            if (!($edge instanceof $class)) {
                throw new InvalidArgumentException('each edge must be a ' . $class);
            }
            $c[$i++] = $edge->value;
        }
        return $c;
    }

    /**
     * @param array<int|string, mixed> $rows
     */
    public static function matrix(FFI $ffi, array $rows, int $n): CData
    {
        $c = $ffi->new('double[' . ($n * $n) . ']');
        $rows = array_values($rows);
        $bad = count($rows) !== $n;
        foreach ($rows as $row) {
            $bad = $bad || !is_array($row) || count($row) !== $n;
        }
        if ($bad) {
            throw new PlatesException(ErrorKind::BadCorrelation, 'corr', 'the matrix must have ' . $n . ' rows of ' . $n . ' numbers');
        }
        $i = 0;
        foreach ($rows as $row) {
            foreach ($row as $value) {
                $c[$i++] = (float) $value;
            }
        }
        return $c;
    }

    public static function propagation(CData $value, CData $std, CData $note, CData $grad, int $outputs, int $inputs): Propagation
    {
        $values = [];
        $stds = [];
        $notes = [];
        $gradient = [];
        for ($o = 0; $o < $outputs; $o++) {
            $values[] = $value[$o];
            $stds[] = $std[$o];
            $notes[] = $note[$o];
            $row = [];
            for ($i = 0; $i < $inputs; $i++) {
                $row[] = $grad[$o * $inputs + $i];
            }
            $gradient[] = $row;
        }
        return new Propagation($values, $stds, $notes, $gradient);
    }
}
