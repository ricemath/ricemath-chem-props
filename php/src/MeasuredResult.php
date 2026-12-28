<?php

declare(strict_types=1);

namespace RiceMath\ChemProps;

/** A result with a standard deviation and a note (0, or the kind and position of a warning). */
final readonly class MeasuredResult
{
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public string $noteText,
    ) {
    }
}
