<?php

declare(strict_types=1);

namespace RiceMath\ChemProps;

/** A propagated result and the gradient of the function at the inputs. */
final readonly class Propagated
{
    /** @param list<float> $gradient */
    public function __construct(public MeasuredResult $result, public array $gradient)
    {
    }
}
