<?php

declare(strict_types=1);

namespace RiceMath\PlatesShells;

/** How the rim of a solid round plate is held. */
enum Edge: int
{
    case SimplySupported = 0;
    case Clamped = 1;
}

/** How one edge of an annular plate is held. */
enum AnnularEdge: int
{
    case SimplySupported = 0;
    case Clamped = 1;
    case Guided = 2;
    case Free = 3;
}

/** How one side of a rectangular plate is held. */
enum LevyEdge: int
{
    case SimplySupported = 0;
    case Clamped = 1;
    case Free = 2;
}

/** A plate: the Young modulus, the thickness and the Poisson ratio. */
final readonly class Plate
{
    public function __construct(public float $e, public float $h, public float $nu)
    {
    }
}

/** A number with its standard deviation. */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev = 0.0)
    {
        if (!is_finite($stdDev) || $stdDev < 0.0) {
            throw new PlatesException(
                ErrorKind::BadStdDev,
                'std_dev',
                'the standard deviation must be finite and not negative',
            );
        }
    }

    /** A number with no uncertainty. */
    public static function exact(float $value): self
    {
        return new self($value, 0.0);
    }
}

/** A plate with a standard deviation for each number. */
final readonly class MeasuredPlate
{
    public function __construct(public Measured $e, public Measured $h, public Measured $nu)
    {
    }
}

/** One result number with its standard deviation and its note. */
final readonly class Output
{
    public function __construct(public float $value, public float $stdDev, public int $note)
    {
    }

    /** True when the value and the standard deviation are numbers. */
    public function isAvailable(): bool
    {
        return ($this->note & 255) !== 2;
    }

    /** The warning of the note, or null when the note is 0. */
    public function warning(): ?string
    {
        $kind = $this->note & 255;
        if ($kind === 0) {
            return null;
        }
        $position = ($this->note >> 8) - 1;
        $text = $kind === 1 ? 'near_limit' : 'unavailable';
        return $text . ' at input ' . $position;
    }
}

/** The sum of a series and the number of terms used. */
final readonly class SeriesResult
{
    public function __construct(public float $sum, public int $terms)
    {
    }
}

/** Result of a propagation call: one list for each output; the gradient has one row for each output. */
final readonly class Propagation
{
    /**
     * @param list<float> $values
     * @param list<float> $stdDevs
     * @param list<int> $notes
     * @param list<list<float>> $gradient
     */
    public function __construct(
        public array $values,
        public array $stdDevs,
        public array $notes,
        public array $gradient,
    ) {
    }
}
