<?php

declare(strict_types=1);

// Helpers that the test programs share. A test is a plain program; exit code 1 means a failure.

require __DIR__ . '/../src/autoload.php';

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): never {
    throw new ErrorException($text, 0, $no, $file, $line);
});

use RiceMath\ChemProps\ChemProps;

function repoRoot(): string
{
    return dirname(__DIR__, 2);
}

function fail(string $test, array $failures): never
{
    foreach (array_slice($failures, 0, 20) as $f) {
        fwrite(STDERR, $f . "\n");
    }
    fwrite(STDERR, $test . ' FAILED: ' . count($failures) . " problem(s)\n");
    exit(1);
}

function camelName(string $snake): string
{
    $parts = explode('_', $snake);
    return $parts[0] . implode('', array_map('ucfirst', array_slice($parts, 1)));
}

/** @return array<string, list<array{string, bool, string}>> the plain and uncertain functions of the headers */
function headerFunctions(): array
{
    $out = [];
    foreach (['ricemath_chemprops.h', 'ricemath_chemprops_uncertain.h'] as $file) {
        $text = (string) file_get_contents(repoRoot() . '/capi/include/' . $file);
        preg_match_all('/^(?:const char \*|int32_t )(rm_chemprops_\w+)\((.*?)\);/m', $text, $m, PREG_SET_ORDER);
        foreach ($m as $hit) {
            if (preg_match('/_(ratio|i64)$/', $hit[1]) === 1) {
                // The exact-number forms of this language come with its own task.
                continue;
            }
            $params = [];
            if ($hit[2] !== 'void') {
                foreach (explode(',', $hit[2]) as $p) {
                    if (!preg_match('/^\s*(?:const\s+)?(\w+)\s*(\*?)\s*(\w+)\s*$/', $p, $q)) {
                        throw new RuntimeException('cannot read parameter ' . $p);
                    }
                    $params[] = [$q[1], $q[2] === '*', $q[3]];
                }
            }
            $out[$hit[1]] = $params;
        }
    }
    return $out;
}

function number(string $s): float
{
    return match ($s) {
        '-', 'nan' => NAN,
        'inf' => INF,
        '-inf' => -INF,
        default => (float) $s,
    };
}

/** @return list<float> */
function numberList(?string $s, string $sep = ','): array
{
    if ($s === null || $s === '-') {
        return [];
    }
    return array_map('number', explode($sep, $s));
}

/** @return list<list<string>> */
function table(string $path): array
{
    $rows = [];
    $head = true;
    foreach (file($path, FILE_IGNORE_NEW_LINES) as $line) {
        if ($line === '' || $line[0] === '#') {
            continue;
        }
        if ($head) {
            $head = false;
            continue;
        }
        $rows[] = explode("\t", $line);
    }
    return $rows;
}

function callChem(string $name, array $args): mixed
{
    return [ChemProps::class, $name](...$args);
}

/** Run a PHP child process. @return array{int, string} the exit code and the output */
function child(array $args, array $env): array
{
    $cmd = array_merge([PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', '-d', 'display_errors=1'], $args);
    $proc = proc_open($cmd, [1 => ['pipe', 'w'], 2 => ['redirect', 1]], $pipes, repoRoot(), $env);
    $out = (string) stream_get_contents($pipes[1]);
    fclose($pipes[1]);
    return [proc_close($proc), $out];
}

function libraryPath(): string
{
    $lib = getenv('RICEMATH_CHEM_PROPS_LIB');
    return is_string($lib) && $lib !== '' ? $lib : repoRoot() . '/target/release/libricemath_chem_props_capi.so';
}
