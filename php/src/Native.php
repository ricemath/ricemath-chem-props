<?php

declare(strict_types=1);

namespace RiceMath\ChemProps;

use FFI;
use FFI\CData;
use InvalidArgumentException;

/** The loader of the C library and the helpers of the generated wrapper. */
final class Native
{
    private const LIB_NAME = 'ricemath_chem_props_capi';
    private static ?FFI $ffi = null;

    /** The file names that the loader tries, in order. */
    public static function candidates(): array
    {
        $env = getenv('RICEMATH_CHEM_PROPS_LIB');
        $file = match (PHP_OS_FAMILY) {
            'Windows' => self::LIB_NAME . '.dll',
            'Darwin' => 'lib' . self::LIB_NAME . '.dylib',
            default => 'lib' . self::LIB_NAME . '.so',
        };
        $list = [];
        if (is_string($env) && $env !== '') {
            $list[] = $env;
        }
        $list[] = dirname(__DIR__) . DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR . $file;
        $list[] = $file;
        return $list;
    }

    public static function ffi(): FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        if (!extension_loaded('ffi')) {
            throw new ChemPropsException(ErrorKind::LibraryNotFound, 'the PHP extension ffi is not loaded; set ffi.enable=1 (or preload) and load ext-ffi');
        }
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $declarations = (string) preg_replace('~/\*.*?\*/~s', '', $declarations);
        $tried = [];
        foreach (self::candidates() as $path) {
            if (str_contains($path, DIRECTORY_SEPARATOR) && !is_file($path)) {
                $tried[] = $path . ' (no such file)';
                continue;
            }
            try {
                self::$ffi = FFI::cdef($declarations, $path);
                return self::$ffi;
            } catch (FFI\Exception $e) {
                $tried[] = $path . ' (' . $e->getMessage() . ')';
            }
        }
        $message = 'cannot load the chemprops C library; tried: ' . implode('; ', $tried)
            . '. Set RICEMATH_CHEM_PROPS_LIB to the full path of the file.';
        throw new ChemPropsException(ErrorKind::LibraryNotFound, $message);
    }

    /** Check a status code; throw the exception with the detail when it is not 0. */
    public static function check(int $code, CData $detail): void
    {
        if ($code === 0) {
            return;
        }
        $d = $detail[0];
        $set = (int) $d->set;
        $kind = ErrorKind::tryFrom($code & 255) ?? ErrorKind::UnknownError;
        $field = FFI::string($d->field);
        $reason = FFI::string($d->reason);
        $position = ($code >> 8) - 1;
        throw new ChemPropsException(
            $kind,
            ($field !== '' ? $field . ' ' : '') . 'error reason: ' . $reason . ' (' . $kind->name . ')',
            $position,
            $field,
            $reason,
            ($set & 1) !== 0 ? (int) $d->expected : null,
            ($set & 2) !== 0 ? (int) $d->found : null,
            ($set & 4) !== 0 ? (int) $d->index : null,
            ($set & 8) !== 0 ? (float) $d->expected_value : null,
            ($set & 16) !== 0 ? (float) $d->found_value : null,
        );
    }

    /**
     * Copy a PHP list to a C array. A fixed size is checked; null takes the size of the list.
     *
     * @param array<int|float> $values
     */
    public static function array(FFI $ffi, string $type, array $values, ?int $size, string $name): CData
    {
        $values = array_values($values);
        if ($size !== null && count($values) !== $size) {
            $text = $name . ' needs ' . $size . ' numbers, got ' . count($values);
            throw new InvalidArgumentException($text);
        }
        $array = $ffi->new($type . '[' . max(count($values), 1) . ']');
        foreach ($values as $i => $v) {
            $array[$i] = (float) $v;
        }
        return $array;
    }

    public static function measured(FFI $ffi, string $type, Measured $m): CData
    {
        $c = $ffi->new($type);
        $c->value = $m->value;
        $c->std_dev = $m->stdDev;
        return $c;
    }

    public static function record(FFI $ffi, Record $r): CData
    {
        $array = $ffi->new('RmChempropsRecord[1]');
        $c = $array[0];
        $c->present = 1;
        $c->form = $r->form;
        $c->count = $r->count;
        $c->tmin = $r->tmin;
        $c->tmax = $r->tmax;
        foreach (array_values($r->coefficients) as $i => $v) {
            if ($i < 8) {
                $c->coefficients[$i] = $v;
            }
        }
        return $array;
    }

    public static function recordOut(CData $c): ?Record
    {
        if ((int) $c->present === 0) {
            return null;
        }
        $coefficients = [];
        for ($i = 0; $i < 8; $i++) {
            $coefficients[] = (float) $c->coefficients[$i];
        }
        return new Record((int) $c->form, (int) $c->count, (float) $c->tmin, (float) $c->tmax, $coefficients);
    }

    public static function measuredOut(CData $c): MeasuredResult
    {
        $note = (int) $c->note;
        $text = $note === 0 ? '' : ChemProps::noteText($note & 255);
        return new MeasuredResult((float) $c->value, (float) $c->std_dev, $note, $text);
    }

    /**
     * Return the numbers of a C array as a PHP list.
     *
     * @return list<float>
     */
    public static function list(CData $array): array
    {
        $out = [];
        $n = FFI::sizeof($array) / FFI::sizeof($array[0]);
        for ($i = 0; $i < $n; $i++) {
            $out[] = (float) $array[$i];
        }
        return $out;
    }
}
