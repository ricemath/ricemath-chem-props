<?php

declare(strict_types=1);

require __DIR__ . '/../src/autoload.php';

use RiceMath\ChemProps\ChemProps;
use RiceMath\ChemProps\ChemPropsException;
use RiceMath\ChemProps\Measured;

$p = ChemProps::antoinePressure(4.0, 1200.0, -50.0, 300.0);
printf("pressure: %.6f Pa\n", $p);
$m = ChemProps::antoinePressureU(Measured::exact(4.0), Measured::exact(1200.0), Measured::exact(-50.0), new Measured(300.0, 0.5));
printf("same value: %s\n", $m->value === $p ? 'true' : 'false');
printf("has standard deviation: %s\n", $m->stdDev > 0.0 ? 'true' : 'false');
printf("note: %d\n", $m->note);
try {
    ChemProps::cgTc(-1.0);
} catch (ChemPropsException $e) {
    printf("%s\n", $e->getMessage());
}
