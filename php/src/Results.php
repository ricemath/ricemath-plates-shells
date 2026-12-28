<?php
// DO NOT EDIT: made by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\PlatesShells;

/** The result `Result5` of a call. */
final readonly class Result5
{
    public function __construct(
        public float $w,
        public float $slope,
        public float $mr,
        public float $mt,
        public float $shear,
    ) {
    }
}

/** The result `Result4` of a call. */
final readonly class Result4
{
    public function __construct(
        public float $w,
        public float $slope,
        public float $mx,
        public float $qx,
    ) {
    }
}

/** The result `ResultOffcentre` of a call. */
final readonly class ResultOffcentre
{
    public function __construct(
        public float $w,
        public float $mr,
        public float $mt,
        public float $mrt,
    ) {
    }
}

/** The result `Result2` of a call. */
final readonly class Result2
{
    public function __construct(
        public float $nMeridian,
        public float $nHoop,
    ) {
    }
}

/** The result `ResultMoments` of a call. */
final readonly class ResultMoments
{
    public function __construct(
        public float $w,
        public float $mx,
        public float $my,
        public float $mxy,
    ) {
    }
}

/** The result `Uncertain2` of a call. */
final readonly class Uncertain2
{
    public function __construct(
        public Output $nMeridian,
        public Output $nHoop,
    ) {
    }
}

/** The result `Uncertain5` of a call. */
final readonly class Uncertain5
{
    public function __construct(
        public Output $w,
        public Output $slope,
        public Output $mr,
        public Output $mt,
        public Output $shear,
    ) {
    }
}
