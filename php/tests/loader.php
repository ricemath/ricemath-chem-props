<?php

declare(strict_types=1);

// Given the loader order, when the library is missing or present, then the result matches.

require __DIR__ . '/lib.php';

$failures = [];
$code = 'require "php/src/autoload.php"; try { echo RiceMath\ChemProps\ChemProps::version(); } '
    . 'catch (RiceMath\ChemProps\ChemPropsException $e) { echo "ERR " . $e->kind->name . " " . $e->getMessage(); }';
$base = ['PATH' => (string) getenv('PATH'), 'HOME' => (string) getenv('HOME')];

[$status, $out] = child(['-r', $code], $base + ['RICEMATH_CHEM_PROPS_LIB' => libraryPath()]);
if ($status !== 0 || str_starts_with($out, 'ERR') || $out === '') {
    $failures[] = "the environment variable did not load the library: $out";
}
$missing = '/nonexistent-folder/libricemath_chem_props_capi.so';
[, $out] = child(['-r', $code], $base + ['RICEMATH_CHEM_PROPS_LIB' => $missing]);
if (!str_starts_with($out, 'ERR LibraryNotFound')) {
    $failures[] = "a wrong path did not give LibraryNotFound: $out";
}
foreach ([$missing, 'php/lib', 'libricemath_chem_props_capi.so'] as $named) {
    if (!str_contains($out, $named)) {
        $failures[] = "the message does not name $named: $out";
    }
}
if (strpos($out, $missing) > strpos($out, 'php/lib')) {
    $failures[] = 'the environment variable must come first';
}
[, $out] = child(['-r', $code], $base);
if (!str_contains($out, 'php/lib') && !str_contains($out, 'php' . DIRECTORY_SEPARATOR . 'lib') && !str_starts_with($out, 'ERR') === false) {
    $failures[] = "the message of an unset variable does not name php/lib: $out";
}
if ($failures !== []) {
    fail('loader', $failures);
}
echo "loader OK\n";
