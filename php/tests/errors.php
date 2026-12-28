<?php

declare(strict_types=1);

// Given bad inputs, when they are passed, then the package throws the documented exception.

require __DIR__ . '/lib.php';

use RiceMath\ChemProps\ChemProps;
use RiceMath\ChemProps\ChemPropsException;
use RiceMath\ChemProps\ErrorKind;
use RiceMath\ChemProps\Measured;

$failures = [];
function check(bool $ok, string $what, array &$failures): void
{
    if (!$ok) {
        $failures[] = $what;
    }
}

try {
    ChemProps::cgTc(-1.0);
    $failures[] = 'cgTc(-1) did not throw';
} catch (ChemPropsException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'kind is InvalidInput', $failures);
    check($e->field === 'sum', 'field is sum, got ' . $e->field, $failures);
    check($e->position === 0, 'position is 0, got ' . $e->position, $failures);
    check($e->reason !== '', 'reason is set', $failures);
}
try {
    ChemProps::cgTcF32(NAN);
    $failures[] = 'cgTcF32(NAN) did not throw';
} catch (ChemPropsException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'f32 kind is InvalidInput', $failures);
}
try {
    ChemProps::dippr100([1.0, 2.0], 300.0);
    $failures[] = 'a short array did not throw';
} catch (InvalidArgumentException $e) {
    check(str_contains($e->getMessage(), 'needs 5 numbers'), 'array message: ' . $e->getMessage(), $failures);
}
try {
    ChemProps::antoinePressureU(new Measured(NAN), Measured::exact(1200.0), Measured::exact(-50.0), Measured::exact(300.0));
    $failures[] = 'a NAN measured input did not throw';
} catch (ChemPropsException $e) {
    check($e->position === 0, 'measured error position', $failures);
}
check(ChemProps::version() !== '', 'version is not empty', $failures);
check(ChemProps::errorKindName(1) !== '', 'error kind name', $failures);
check(ChemProps::errorKind(1 + 256) === 1, 'error kind of a code', $failures);
check(ChemProps::isInchikey('not a key') === false, 'is_inchikey of text', $failures);
check(ChemProps::parseRecord('') === null && ChemProps::parseRecord('# a comment') === null, 'empty record lines', $failures);

$plain = ChemProps::antoinePressure(4.0, 1200.0, -50.0, 300.0);
$m = ChemProps::antoinePressureU(Measured::exact(4.0), Measured::exact(1200.0), Measured::exact(-50.0), new Measured(300.0, 0.5));
check($m->value === $plain, 'uncertain value equals plain value', $failures);
check($m->stdDev > 0.0 && $m->note === 0 && $m->noteText === '', 'uncertain result has a standard deviation and no note', $failures);
$p = ChemProps::antoinePressurePropagate([4.0, 1200.0, -50.0, 300.0], [0.0, 0.0, 0.0, 0.5]);
check(abs($p->result->stdDev - $m->stdDev) <= 1e-12 * $m->stdDev, 'propagate agrees with the uncertain call', $failures);
check(count($p->gradient) === 4, 'gradient has one number for each input', $failures);
try {
    ChemProps::antoinePressurePropagate([4.0, 1200.0, -50.0, 300.0], [0.0, 0.0, 0.0], null);
    $failures[] = 'a short u did not throw';
} catch (InvalidArgumentException) {
    // expected
}
$f32 = ChemProps::antoinePressureUF32(Measured::exact(4.0), Measured::exact(1200.0), Measured::exact(-50.0), new Measured(300.0, 0.5));
check(abs($f32->value - $plain) <= 1e-5 * $plain, 'f32 uncertain value', $failures);

if ($failures !== []) {
    fail('errors', $failures);
}
echo "errors OK\n";
