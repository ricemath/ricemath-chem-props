<?php

declare(strict_types=1);

// Given php/README.md, when the page is checked, then its example runs and prints the shown output.

require __DIR__ . '/lib.php';

$failures = [];
$page = (string) file_get_contents(repoRoot() . '/php/README.md');
if (str_contains($page, '<!-- package: in preparation -->')) {
    $failures[] = 'the page still says that the package is in preparation';
}
$at = strpos($page, "## Example\n");
if ($at === false || !preg_match('/```php\n(.*?)```\s*It prints:\s*```\n(.*?)```/s', $page, $m, 0, $at)) {
    fail('page', ['the page has no example with its output']);
}
$example = (string) file_get_contents(__DIR__ . '/example.php');
if (trim($m[1]) !== trim($example)) {
    $failures[] = 'the example of the page is not php/tests/example.php';
}
[$status, $out] = child([__DIR__ . '/example.php'], ['PATH' => (string) getenv('PATH'), 'RICEMATH_CHEM_PROPS_LIB' => libraryPath()]);
if ($status !== 0 || trim($out) !== trim($m[2])) {
    $failures[] = "the example prints:\n$out\nbut the page shows:\n{$m[2]}";
}
$start = strpos($page, '<!-- functions:begin -->');
$end = strpos($page, '<!-- functions:end -->');
$tableText = $start === false || $end === false ? '' : substr($page, $start, $end - $start);
$lines = 0;
foreach (array_keys(headerFunctions()) as $name) {
    $method = camelName(substr($name, strlen('rm_chemprops_')));
    $lines++;
    if (!str_contains($tableText, '`' . $method . '`')) {
        $failures[] = "the table of the page has no line for $method";
    }
}
if ($lines === 0) {
    $failures[] = 'no function in the headers';
}
foreach (['Release notes', 'How to read an error', 'ffi.enable', 'Numbers with a standard deviation'] as $part) {
    if (!str_contains($page, $part)) {
        $failures[] = "the page has no part '$part'";
    }
}
if ($failures !== []) {
    fail('page', $failures);
}
echo "page OK\n";
