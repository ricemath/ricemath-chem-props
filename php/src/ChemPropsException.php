<?php

declare(strict_types=1);

namespace RiceMath\ChemProps;

use RuntimeException;

/** The one exception of the package. It holds the error detail of the C library. */
final class ChemPropsException extends RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        string $message,
        public readonly int $position = -1,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        parent::__construct($message, $kind->value);
    }
}
