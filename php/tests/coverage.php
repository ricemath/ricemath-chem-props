<?php

declare(strict_types=1);

// Given each C function of the headers, when this runs, then it has a PHP call or a named reason.

require __DIR__ . '/lib.php';

$names = array_keys(headerFunctions());
if ($names === []) {
    fail('coverage', ['no function found in the C headers']);
}
$wrapper = (string) file_get_contents(repoRoot() . '/php/src/ChemProps.php');
$reasons = [];
foreach (file(repoRoot() . '/php/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) as $line) {
    if ($line === '' || $line[0] === '#') {
        continue;
    }
    $f = explode("\t", $line);
    if (count($f) !== 2 || trim($f[1]) === '') {
        fail('coverage', ["bad line in not-in-this-package.tsv: $line"]);
    }
    $reasons[$f[0]] = $f[1];
}
$failures = [];
$called = 0;
foreach ($names as $name) {
    if (str_contains($wrapper, '$ffi->' . $name . '(')) {
        $called++;
    } elseif (!isset($reasons[$name])) {
        $failures[] = "function $name has no PHP call and no line in php/not-in-this-package.tsv";
    }
}
foreach (array_keys($reasons) as $name) {
    if (!in_array($name, $names, true)) {
        $failures[] = "not-in-this-package.tsv names $name, which is not in the headers";
    }
}
echo 'functions in the headers: ' . count($names) . ", with a PHP call: $called, with a reason: " . count($reasons) . "\n";
if ($failures !== []) {
    fail('coverage', $failures);
}
echo "coverage OK\n";
