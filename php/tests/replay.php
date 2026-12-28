<?php

declare(strict_types=1);

// Given the data that the Java replay test reads, when each row runs through PHP, then it agrees.

require __DIR__ . '/lib.php';

use RiceMath\ChemProps\ChemPropsException;
use RiceMath\ChemProps\ErrorKind;

$root = repoRoot();
$cases = [];
foreach (table($root . '/tests/fixtures/cases.tsv') as $f) {
    $cases[$f[0]][$f[1]] = $f[2];
}
$records = [];
foreach (file($root . '/tests/fixtures/records.tsv', FILE_IGNORE_NEW_LINES) as $line) {
    if ($line !== '' && $line[0] !== '#' && !str_starts_with($line, "record\t")) {
        $tab = strpos($line, "\t");
        $records[substr($line, 0, $tab)] = substr($line, $tab + 1);
    }
}
$header = headerFunctions();

/** @return array{bool, list<float>|ChemPropsException} */
function runRow(array $row, array $cases, array $records, array $header, bool $f32): array
{
    $key = $row[0];
    $c = $cases[$row[1]];
    $t = number($row[2]);
    $x = numberList($row[3]);
    $suffix = $f32 ? '_f32' : '';
    try {
        if ($key === 'parse_record' || $key === 'record_eval') {
            $rec = callChem(camelName('parse_record' . $suffix), [$records[$c['record']]]);
            if ($key === 'record_eval') {
                return [true, [callChem(camelName('record_eval' . $suffix), [$rec, $t])]];
            }
            return [true, array_merge([$rec->tmin, $rec->tmax], $rec->coefficients)];
        }
        $args = [];
        if ($key === 'group_sum') {
            $args = [numberList($c['counts']), numberList($c['values'])];
        } else {
            $xi = 0;
            foreach ($header['rm_chemprops_' . $key . $suffix] as [$type, $pointer, $name]) {
                if ($name === 'out' || $name === 'detail') {
                    continue;
                }
                if ($pointer) {
                    $args[] = numberList($c[$name]);
                } elseif ($name === 't') {
                    $args[] = $t;
                } elseif (isset($c[$name])) {
                    $args[] = numberList($c[$name])[0];
                } else {
                    $args[] = $x[$xi++];
                }
            }
        }
        return [true, [callChem(camelName($key . $suffix), $args)]];
    } catch (ChemPropsException $e) {
        return [false, $e];
    }
}

/** @return list<string> */
function replay(string $file, bool $f32, array $cases, array $records, array $header, array &$counts): array
{
    $eps = 2.0 ** ($f32 ? -23 : -52);
    $failures = [];
    foreach (table(repoRoot() . '/tests/fixtures/' . $file) as $row) {
        [$ok, $got] = runRow($row, $cases, $records, $header, $f32);
        $counts[0]++;
        $at = "$file {$row[0]} case {$row[1]} t {$row[2]} x {$row[3]} i {$row[4]}";
        if ($row[5] !== '-') {
            $counts[1]++;
            if ($ok) {
                $failures[] = "$at: expected error {$row[5]}, got a value";
            } elseif (str_starts_with($row[5], 'InvalidInput:')) {
                $field = substr($row[5], strlen('InvalidInput:'));
                if ($got->kind !== ErrorKind::InvalidInput || $got->field !== $field) {
                    $failures[] = "$at: expected {$row[5]}, got " . $got->getMessage();
                }
            } elseif ($got->kind !== ErrorKind::NoValue) {
                $failures[] = "$at: expected NoValue, got " . $got->getMessage();
            }
            continue;
        }
        if (!$ok) {
            $failures[] = "$at: unexpected " . $got->getMessage();
            continue;
        }
        $y = $got[$row[4] === '-' ? 0 : (int) $row[4]];
        $want = number($row[6]);
        $bound = number($row[8]) * $eps * number($row[7]);
        if (!(abs($y - $want) <= $bound)) {
            $failures[] = "$at: got $y oracle $want bound $bound";
        }
    }
    return $failures;
}

/** Replay the inverse and mixture data. @return list<string> */
function expansion(): array
{
    $failures = [];
    $count = 0;
    foreach ([false, true] as $single) {
        foreach (['inverse', 'mixture'] as $file) {
            foreach (file(repoRoot() . "/tests/data/$file.tsv", FILE_IGNORE_NEW_LINES) as $line) {
                if ($line === '' || $line[0] === '#') {
                    continue;
                }
                $f = explode("\t", $line);
                $inverse = $file === 'inverse';
                $kay = str_starts_with($f[0], 'kay_');
                $values = [];
                if ($inverse || $kay) {
                    $a = numberList($f[1], ' ');
                    $n = $inverse ? ((str_starts_with($f[0], 'wagner') || preg_match('/^dippr_10[25]_/', $f[0])) ? 4 : 5) : count($a);
                    $values[] = array_slice($a, 0, $n);
                    if ($inverse) {
                        array_push($values, ...array_slice($a, $n));
                    } else {
                        $values[] = numberList($f[2], ' ');
                    }
                }
                $first = $inverse ? 3 : ($kay ? 4 : 1);
                $end = $inverse ? 6 : ($f[3] === '-' ? 3 : 4);
                for ($i = $first; $i < $end; $i++) {
                    $values[] = (float) $f[$i];
                }
                $name = camelName($f[0] . ($single ? '_f32' : ''));
                $got = callChem($name, $values);
                $want = (float) $f[$inverse ? 2 : 4];
                $eps = 2.0 ** ($single ? -23 : -52);
                $tol = $inverse ? ($single ? 1e-5 : 1e-8) * $want : 4 * $eps * max(abs($want), 1e-300);
                if (!(abs($got - $want) <= $tol)) {
                    $failures[] = "$line: $got";
                }
                $values[0] = is_array($values[0]) ? [NAN] : NAN;
                try {
                    callChem($name, $values);
                    $failures[] = 'invalid input accepted: ' . $f[0];
                } catch (ChemPropsException | InvalidArgumentException) {
                    // expected
                }
                $count++;
            }
        }
    }
    echo "expansion references and invalid inputs: $count rows\n";
    if ($count === 0) {
        $failures[] = 'no expansion rows';
    }
    return $failures;
}

$c64 = [0, 0];
$c32 = [0, 0];
$failures = expansion();
$failures = array_merge($failures, replay('values.tsv', false, $cases, $records, $header, $c64));
$failures = array_merge($failures, replay('values_f32.tsv', true, $cases, $records, $header, $c32));
echo "replay f64 rows {$c64[0]} error rows {$c64[1]}\n";
echo "replay f32 rows {$c32[0]} error rows {$c32[1]}\n";
if ($c64[0] < 1000 || $c32[0] < 1000 || $c64[1] === 0) {
    $failures[] = 'too few rows replayed';
}
$replayed = [];
foreach (['values.tsv', 'values_f32.tsv'] as $file) {
    foreach (table(repoRoot() . '/tests/fixtures/' . $file) as $row) {
        $replayed[$row[0]] = true;
    }
}
$inData = (string) file_get_contents(repoRoot() . '/tests/data/inverse.tsv') . (string) file_get_contents(repoRoot() . '/tests/data/mixture.tsv');
foreach (array_keys($header) as $name) {
    $base = substr($name, strlen('rm_chemprops_'));
    if (preg_match('/(_f32|_u|_propagate)$/', $base) || isset($replayed[$base]) || str_contains($inData, "\n" . $base . "\t")) {
        continue;
    }
    echo "no replay data: $base (the data of the Java tests has no row for it)\n";
}
if ($failures !== []) {
    fail('replay', $failures);
}
echo "replay OK\n";
