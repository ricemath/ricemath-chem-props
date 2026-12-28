<?php

declare(strict_types=1);

namespace RiceMath\ChemProps;

/** A parsed record of coefficients. */
final readonly class Record
{
    /** @param list<float> $coefficients */
    public function __construct(
        public int $form,
        public int $count,
        public float $tmin,
        public float $tmax,
        public array $coefficients,
    ) {
    }
}
