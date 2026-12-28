<?php

// DO NOT EDIT: made by python3 -I tools/gen_php.py
// Source: the two C headers of the capi folder.
declare(strict_types=1);

namespace RiceMath\ChemProps;

use FFI;

/** The functions of the C library. */
final class ChemProps
{
    /** Returns the low-byte error kind, without units. */
    public static function errorKind(int $code): int
    {
        $ffi = Native::ffi();
        return $ffi->rm_chemprops_error_kind($code);
    }

    /** Returns a static zero-terminated error kind name, without units. */
    public static function errorKindName(int $code): string
    {
        $ffi = Native::ffi();
        return FFI::string($ffi->rm_chemprops_error_kind_name($code));
    }

    /** Returns the static zero-terminated crate version, without units. */
    public static function version(): string
    {
        $ffi = Native::ffi();
        return FFI::string($ffi->rm_chemprops_version());
    }

    /** Checks `InChIKey` syntax; output is dimensionless (0 or 1). */
    public static function isInchikey(string $key): bool
    {
        $ffi = Native::ffi();
        $out = $ffi->new('int32_t[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_is_inchikey($key, strlen($key), $out, $detail), $detail);
        return $out[0] !== 0;
    }

    /** Checks `InChIKey` syntax; output is dimensionless (0 or 1). */
    public static function isInchikeyF32(string $key): bool
    {
        $ffi = Native::ffi();
        $out = $ffi->new('int32_t[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_is_inchikey_f32($key, strlen($key), $out, $detail), $detail);
        return $out[0] !== 0;
    }

    /** Core `cg_tc`; result in K. */
    public static function cgTc(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_tc($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `cg_tc`; result in K. */
    public static function cgTcF32(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_tc_f32($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `cg_pc`; result in Pa. */
    public static function cgPc(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_pc($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `cg_pc`; result in Pa. */
    public static function cgPcF32(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_pc_f32($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `cg_vc`; result in m^3/mol. */
    public static function cgVc(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_vc($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `cg_vc`; result in m^3/mol. */
    public static function cgVcF32(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_vc_f32($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `cg_tb`; result in K. */
    public static function cgTb(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_tb($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `cg_tb`; result in K. */
    public static function cgTbF32(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_tb_f32($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `cg_tm`; result in K. */
    public static function cgTm(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_tm($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `cg_tm`; result in K. */
    public static function cgTmF32(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_tm_f32($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `cg_omega`; result in dimensionless. */
    public static function cgOmega(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_omega($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `cg_omega`; result in dimensionless. */
    public static function cgOmegaF32(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_omega_f32($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `rackett_volume`; result in m^3/mol. */
    public static function rackettVolume(float $tc, float $pc, float $zra, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_rackett_volume($tc, $pc, $zra, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `rackett_volume`; result in m^3/mol. */
    public static function rackettVolumeF32(float $tc, float $pc, float $zra, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_rackett_volume_f32($tc, $pc, $zra, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `rackett_volume_ref`; result in m^3/mol. */
    public static function rackettVolumeRef(float $tc, float $zra, float $tRef, float $vRef, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_rackett_volume_ref($tc, $zra, $tRef, $vRef, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `rackett_volume_ref`; result in m^3/mol. */
    public static function rackettVolumeRefF32(float $tc, float $zra, float $tRef, float $vRef, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_rackett_volume_ref_f32($tc, $zra, $tRef, $vRef, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `costald_volume`; result in m^3/mol. */
    public static function costaldVolume(float $tc, float $vStar, float $omega, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_costald_volume($tc, $vStar, $omega, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `costald_volume`; result in m^3/mol. */
    public static function costaldVolumeF32(float $tc, float $vStar, float $omega, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_costald_volume_f32($tc, $vStar, $omega, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_100`; result in caller coefficient units. */
    public static function dippr100(array $c, float $t): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'double', $c, 5, 'c');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_100($cC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_100`; result in caller coefficient units. */
    public static function dippr100F32(array $c, float $t): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'float', $c, 5, 'c');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_100_f32($cC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_101`; result in caller coefficient units. */
    public static function dippr101(array $c, float $t): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'double', $c, 5, 'c');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_101($cC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_101`; result in caller coefficient units. */
    public static function dippr101F32(array $c, float $t): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'float', $c, 5, 'c');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_101_f32($cC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_102`; result in caller coefficient units. */
    public static function dippr102(array $c, float $t): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'double', $c, 4, 'c');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_102($cC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_102`; result in caller coefficient units. */
    public static function dippr102F32(array $c, float $t): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'float', $c, 4, 'c');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_102_f32($cC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_104`; result in caller coefficient units. */
    public static function dippr104(array $c, float $t): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'double', $c, 5, 'c');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_104($cC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_104`; result in caller coefficient units. */
    public static function dippr104F32(array $c, float $t): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'float', $c, 5, 'c');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_104_f32($cC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_105`; result in caller coefficient units. */
    public static function dippr105(array $c, float $t): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'double', $c, 4, 'c');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_105($cC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_105`; result in caller coefficient units. */
    public static function dippr105F32(array $c, float $t): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'float', $c, 4, 'c');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_105_f32($cC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_106`; result in caller coefficient units. */
    public static function dippr106(array $c, float $tc, float $t): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'double', $c, 5, 'c');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_106($cC, $tc, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_106`; result in caller coefficient units. */
    public static function dippr106F32(array $c, float $tc, float $t): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'float', $c, 5, 'c');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_106_f32($cC, $tc, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_107`; result in caller coefficient units. */
    public static function dippr107(array $c, float $t): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'double', $c, 5, 'c');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_107($cC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_107`; result in caller coefficient units. */
    public static function dippr107F32(array $c, float $t): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'float', $c, 5, 'c');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_107_f32($cC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `group_sum`; result in caller contribution units. */
    public static function groupSum(array $counts, array $values): float
    {
        $ffi = Native::ffi();
        $countsC = Native::array($ffi, 'double', $counts, null, 'counts');
        $valuesC = Native::array($ffi, 'double', $values, null, 'values');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_group_sum($countsC, count($counts), $valuesC, count($values), $out, $detail), $detail);
        return $out[0];
    }

    /** Core `group_sum`; result in caller contribution units. */
    public static function groupSumF32(array $counts, array $values): float
    {
        $ffi = Native::ffi();
        $countsC = Native::array($ffi, 'float', $counts, null, 'counts');
        $valuesC = Native::array($ffi, 'float', $values, null, 'values');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_group_sum_f32($countsC, count($counts), $valuesC, count($values), $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_tb`; result in K. */
    public static function jobackTb(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_tb($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_tb`; result in K. */
    public static function jobackTbF32(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_tb_f32($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_tm`; result in K. */
    public static function jobackTm(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_tm($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_tm`; result in K. */
    public static function jobackTmF32(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_tm_f32($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_tc`; result in K. */
    public static function jobackTc(float $tb, float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_tc($tb, $sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_tc`; result in K. */
    public static function jobackTcF32(float $tb, float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_tc_f32($tb, $sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_pc`; result in Pa. */
    public static function jobackPc(float $atoms, float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_pc($atoms, $sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_pc`; result in Pa. */
    public static function jobackPcF32(float $atoms, float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_pc_f32($atoms, $sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_vc`; result in m^3/mol. */
    public static function jobackVc(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_vc($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_vc`; result in m^3/mol. */
    public static function jobackVcF32(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_vc_f32($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_hf`; result in J/mol. */
    public static function jobackHf(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_hf($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_hf`; result in J/mol. */
    public static function jobackHfF32(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_hf_f32($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_gf`; result in J/mol. */
    public static function jobackGf(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_gf($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_gf`; result in J/mol. */
    public static function jobackGfF32(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_gf_f32($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_hvap`; result in J/mol. */
    public static function jobackHvap(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_hvap($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_hvap`; result in J/mol. */
    public static function jobackHvapF32(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_hvap_f32($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_hfus`; result in J/mol. */
    public static function jobackHfus(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_hfus($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_hfus`; result in J/mol. */
    public static function jobackHfusF32(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_hfus_f32($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_cp`; result in J/(mol K). */
    public static function jobackCp(array $sums, float $t): float
    {
        $ffi = Native::ffi();
        $sumsC = Native::array($ffi, 'double', $sums, 4, 'sums');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_cp($sumsC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_cp`; result in J/(mol K). */
    public static function jobackCpF32(array $sums, float $t): float
    {
        $ffi = Native::ffi();
        $sumsC = Native::array($ffi, 'float', $sums, 4, 'sums');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_cp_f32($sumsC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_viscosity`; result in Pa s. */
    public static function jobackViscosity(float $mw, array $sums, float $t): float
    {
        $ffi = Native::ffi();
        $sumsC = Native::array($ffi, 'double', $sums, 2, 'sums');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_viscosity($mw, $sumsC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `joback_viscosity`; result in Pa s. */
    public static function jobackViscosityF32(float $mw, array $sums, float $t): float
    {
        $ffi = Native::ffi();
        $sumsC = Native::array($ffi, 'float', $sums, 2, 'sums');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_viscosity_f32($mw, $sumsC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `lydersen_tc`; result in K. */
    public static function lydersenTc(float $tb, float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lydersen_tc($tb, $sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `lydersen_tc`; result in K. */
    public static function lydersenTcF32(float $tb, float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lydersen_tc_f32($tb, $sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `lydersen_pc`; result in Pa. */
    public static function lydersenPc(float $mw, float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lydersen_pc($mw, $sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `lydersen_pc`; result in Pa. */
    public static function lydersenPcF32(float $mw, float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lydersen_pc_f32($mw, $sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `lydersen_vc`; result in m^3/mol. */
    public static function lydersenVc(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lydersen_vc($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `lydersen_vc`; result in m^3/mol. */
    public static function lydersenVcF32(float $sum): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lydersen_vc_f32($sum, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `nasa7_cp_r`; result dimensionless. */
    public static function nasa7CpR(array $a, float $t): float
    {
        $ffi = Native::ffi();
        $aC = Native::array($ffi, 'double', $a, 7, 'a');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_nasa7_cp_r($aC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `nasa7_cp_r`; result dimensionless. */
    public static function nasa7CpRF32(array $a, float $t): float
    {
        $ffi = Native::ffi();
        $aC = Native::array($ffi, 'float', $a, 7, 'a');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_nasa7_cp_r_f32($aC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `nasa7_h_rt`; result dimensionless. */
    public static function nasa7HRt(array $a, float $t): float
    {
        $ffi = Native::ffi();
        $aC = Native::array($ffi, 'double', $a, 7, 'a');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_nasa7_h_rt($aC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `nasa7_h_rt`; result dimensionless. */
    public static function nasa7HRtF32(array $a, float $t): float
    {
        $ffi = Native::ffi();
        $aC = Native::array($ffi, 'float', $a, 7, 'a');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_nasa7_h_rt_f32($aC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `nasa7_s_r`; result dimensionless. */
    public static function nasa7SR(array $a, float $t): float
    {
        $ffi = Native::ffi();
        $aC = Native::array($ffi, 'double', $a, 7, 'a');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_nasa7_s_r($aC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `nasa7_s_r`; result dimensionless. */
    public static function nasa7SRF32(array $a, float $t): float
    {
        $ffi = Native::ffi();
        $aC = Native::array($ffi, 'float', $a, 7, 'a');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_nasa7_s_r_f32($aC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `nasa9_cp_r`; result dimensionless. */
    public static function nasa9CpR(array $a, float $t): float
    {
        $ffi = Native::ffi();
        $aC = Native::array($ffi, 'double', $a, 9, 'a');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_nasa9_cp_r($aC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `nasa9_cp_r`; result dimensionless. */
    public static function nasa9CpRF32(array $a, float $t): float
    {
        $ffi = Native::ffi();
        $aC = Native::array($ffi, 'float', $a, 9, 'a');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_nasa9_cp_r_f32($aC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `nasa9_h_rt`; result dimensionless. */
    public static function nasa9HRt(array $a, float $t): float
    {
        $ffi = Native::ffi();
        $aC = Native::array($ffi, 'double', $a, 9, 'a');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_nasa9_h_rt($aC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `nasa9_h_rt`; result dimensionless. */
    public static function nasa9HRtF32(array $a, float $t): float
    {
        $ffi = Native::ffi();
        $aC = Native::array($ffi, 'float', $a, 9, 'a');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_nasa9_h_rt_f32($aC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `nasa9_s_r`; result dimensionless. */
    public static function nasa9SR(array $a, float $t): float
    {
        $ffi = Native::ffi();
        $aC = Native::array($ffi, 'double', $a, 9, 'a');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_nasa9_s_r($aC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `nasa9_s_r`; result dimensionless. */
    public static function nasa9SRF32(array $a, float $t): float
    {
        $ffi = Native::ffi();
        $aC = Native::array($ffi, 'float', $a, 9, 'a');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_nasa9_s_r_f32($aC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `shomate_cp`; result in J/(mol K). */
    public static function shomateCp(array $c, float $t): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'double', $c, 8, 'c');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_shomate_cp($cC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `shomate_cp`; result in J/(mol K). */
    public static function shomateCpF32(array $c, float $t): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'float', $c, 8, 'c');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_shomate_cp_f32($cC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `shomate_enthalpy`; result in kJ/mol. */
    public static function shomateEnthalpy(array $c, float $t): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'double', $c, 8, 'c');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_shomate_enthalpy($cC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `shomate_enthalpy`; result in kJ/mol. */
    public static function shomateEnthalpyF32(array $c, float $t): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'float', $c, 8, 'c');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_shomate_enthalpy_f32($cC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `shomate_entropy`; result in J/(mol K). */
    public static function shomateEntropy(array $c, float $t): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'double', $c, 8, 'c');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_shomate_entropy($cC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `shomate_entropy`; result in J/(mol K). */
    public static function shomateEntropyF32(array $c, float $t): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'float', $c, 8, 'c');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_shomate_entropy_f32($cC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `letsou_stiel_viscosity`; result in Pa s. */
    public static function letsouStielViscosity(float $tc, float $pc, float $omega, float $mw, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_letsou_stiel_viscosity($tc, $pc, $omega, $mw, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `letsou_stiel_viscosity`; result in Pa s. */
    public static function letsouStielViscosityF32(float $tc, float $pc, float $omega, float $mw, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_letsou_stiel_viscosity_f32($tc, $pc, $omega, $mw, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `chapman_enskog_viscosity`; result in Pa s. */
    public static function chapmanEnskogViscosity(float $mw, float $sigma, float $epsK, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_chapman_enskog_viscosity($mw, $sigma, $epsK, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `chapman_enskog_viscosity`; result in Pa s. */
    public static function chapmanEnskogViscosityF32(float $mw, float $sigma, float $epsK, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_chapman_enskog_viscosity_f32($mw, $sigma, $epsK, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `sato_riedel_conductivity`; result in W/(m K). */
    public static function satoRiedelConductivity(float $tc, float $tb, float $mw, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_sato_riedel_conductivity($tc, $tb, $mw, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `sato_riedel_conductivity`; result in W/(m K). */
    public static function satoRiedelConductivityF32(float $tc, float $tb, float $mw, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_sato_riedel_conductivity_f32($tc, $tb, $mw, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `eucken_conductivity`; result in W/(m K). */
    public static function euckenConductivity(float $mw, float $cv, float $eta): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_eucken_conductivity($mw, $cv, $eta, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `eucken_conductivity`; result in W/(m K). */
    public static function euckenConductivityF32(float $mw, float $cv, float $eta): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_eucken_conductivity_f32($mw, $cv, $eta, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `eucken_modified_conductivity`; result in W/(m K). */
    public static function euckenModifiedConductivity(float $mw, float $cv, float $eta): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_eucken_modified_conductivity($mw, $cv, $eta, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `eucken_modified_conductivity`; result in W/(m K). */
    public static function euckenModifiedConductivityF32(float $mw, float $cv, float $eta): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_eucken_modified_conductivity_f32($mw, $cv, $eta, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `antoine_pressure`; result in Pa. */
    public static function antoinePressure(float $a, float $b, float $c, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_antoine_pressure($a, $b, $c, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `antoine_pressure`; result in Pa. */
    public static function antoinePressureF32(float $a, float $b, float $c, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_antoine_pressure_f32($a, $b, $c, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `antoine_temperature`; result in K. */
    public static function antoineTemperature(float $a, float $b, float $c, float $p): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_antoine_temperature($a, $b, $c, $p, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `antoine_temperature`; result in K. */
    public static function antoineTemperatureF32(float $a, float $b, float $c, float $p): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_antoine_temperature_f32($a, $b, $c, $p, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `wagner_pressure`; result in Pa. */
    public static function wagnerPressure(array $coef, float $tc, float $pc, float $t): float
    {
        $ffi = Native::ffi();
        $coefC = Native::array($ffi, 'double', $coef, 4, 'coef');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_wagner_pressure($coefC, $tc, $pc, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `wagner_pressure`; result in Pa. */
    public static function wagnerPressureF32(array $coef, float $tc, float $pc, float $t): float
    {
        $ffi = Native::ffi();
        $coefC = Native::array($ffi, 'float', $coef, 4, 'coef');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_wagner_pressure_f32($coefC, $tc, $pc, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `wagner36_pressure`; result in Pa. */
    public static function wagner36Pressure(array $coef, float $tc, float $pc, float $t): float
    {
        $ffi = Native::ffi();
        $coefC = Native::array($ffi, 'double', $coef, 4, 'coef');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_wagner36_pressure($coefC, $tc, $pc, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `wagner36_pressure`; result in Pa. */
    public static function wagner36PressureF32(array $coef, float $tc, float $pc, float $t): float
    {
        $ffi = Native::ffi();
        $coefC = Native::array($ffi, 'float', $coef, 4, 'coef');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_wagner36_pressure_f32($coefC, $tc, $pc, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `lee_kesler_pressure`; result in Pa. */
    public static function leeKeslerPressure(float $tc, float $pc, float $omega, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lee_kesler_pressure($tc, $pc, $omega, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `lee_kesler_pressure`; result in Pa. */
    public static function leeKeslerPressureF32(float $tc, float $pc, float $omega, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lee_kesler_pressure_f32($tc, $pc, $omega, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `ambrose_walton_pressure`; result in Pa. */
    public static function ambroseWaltonPressure(float $tc, float $pc, float $omega, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_ambrose_walton_pressure($tc, $pc, $omega, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `ambrose_walton_pressure`; result in Pa. */
    public static function ambroseWaltonPressureF32(float $tc, float $pc, float $omega, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_ambrose_walton_pressure_f32($tc, $pc, $omega, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `acentric_factor`; result dimensionless. */
    public static function acentricFactor(float $pc, float $psat): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_acentric_factor($pc, $psat, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `acentric_factor`; result dimensionless. */
    public static function acentricFactorF32(float $pc, float $psat): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_acentric_factor_f32($pc, $psat, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `lee_kesler_acentric`; result dimensionless. */
    public static function leeKeslerAcentric(float $tc, float $pc, float $tb): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lee_kesler_acentric($tc, $pc, $tb, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `lee_kesler_acentric`; result dimensionless. */
    public static function leeKeslerAcentricF32(float $tc, float $pc, float $tb): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lee_kesler_acentric_f32($tc, $pc, $tb, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `watson_enthalpy`; result in the unit of `h_ref`. */
    public static function watsonEnthalpy(float $tc, float $tRef, float $hRef, float $n, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_watson_enthalpy($tc, $tRef, $hRef, $n, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `watson_enthalpy`; result in the unit of `h_ref`. */
    public static function watsonEnthalpyF32(float $tc, float $tRef, float $hRef, float $n, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_watson_enthalpy_f32($tc, $tRef, $hRef, $n, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `pitzer_enthalpy`; result in J/mol. */
    public static function pitzerEnthalpy(float $tc, float $omega, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_pitzer_enthalpy($tc, $omega, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `pitzer_enthalpy`; result in J/mol. */
    public static function pitzerEnthalpyF32(float $tc, float $omega, float $t): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_pitzer_enthalpy_f32($tc, $omega, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `riedel_enthalpy`; result in J/mol. */
    public static function riedelEnthalpy(float $tc, float $pc, float $tb): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_riedel_enthalpy($tc, $pc, $tb, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `riedel_enthalpy`; result in J/mol. */
    public static function riedelEnthalpyF32(float $tc, float $pc, float $tb): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_riedel_enthalpy_f32($tc, $pc, $tb, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `chen_enthalpy`; result in J/mol. */
    public static function chenEnthalpy(float $tc, float $pc, float $tb): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_chen_enthalpy($tc, $pc, $tb, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `chen_enthalpy`; result in J/mol. */
    public static function chenEnthalpyF32(float $tc, float $pc, float $tb): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_chen_enthalpy_f32($tc, $pc, $tb, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `parse_record`; reads `line_len` UTF-8 bytes, writes the numeric record (K, caller units). */
    public static function parseRecord(string $line): ?Record
    {
        $ffi = Native::ffi();
        $out = $ffi->new('RmChempropsRecord[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_parse_record($line, strlen($line), $out, $detail), $detail);
        return Native::recordOut($out[0]);
    }

    /** Core `parse_record`; reads `line_len` UTF-8 bytes, writes the numeric record (K, caller units). */
    public static function parseRecordF32(string $line): ?Record
    {
        $ffi = Native::ffi();
        $out = $ffi->new('RmChempropsRecord[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_parse_record_f32($line, strlen($line), $out, $detail), $detail);
        return Native::recordOut($out[0]);
    }

    /** Core `record_eval`; result in the unit of the record form. */
    public static function recordEval(Record $record, float $t): float
    {
        $ffi = Native::ffi();
        $recordC = Native::record($ffi, $record);
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_record_eval($recordC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `record_eval`; result in the unit of the record form. */
    public static function recordEvalF32(Record $record, float $t): float
    {
        $ffi = Native::ffi();
        $recordC = Native::record($ffi, $record);
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_record_eval_f32($recordC, $t, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `wagner_temperature`; result in K. */
    public static function wagnerTemperature(array $coef, float $tc, float $pc, float $p, float $tLo, float $tHi): float
    {
        $ffi = Native::ffi();
        $coefC = Native::array($ffi, 'double', $coef, 4, 'coef');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_wagner_temperature($coefC, $tc, $pc, $p, $tLo, $tHi, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `wagner_temperature`; result in K. */
    public static function wagnerTemperatureF32(array $coef, float $tc, float $pc, float $p, float $tLo, float $tHi): float
    {
        $ffi = Native::ffi();
        $coefC = Native::array($ffi, 'float', $coef, 4, 'coef');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_wagner_temperature_f32($coefC, $tc, $pc, $p, $tLo, $tHi, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `wagner36_temperature`; result in K. */
    public static function wagner36Temperature(array $coef, float $tc, float $pc, float $p, float $tLo, float $tHi): float
    {
        $ffi = Native::ffi();
        $coefC = Native::array($ffi, 'double', $coef, 4, 'coef');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_wagner36_temperature($coefC, $tc, $pc, $p, $tLo, $tHi, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `wagner36_temperature`; result in K. */
    public static function wagner36TemperatureF32(array $coef, float $tc, float $pc, float $p, float $tLo, float $tHi): float
    {
        $ffi = Native::ffi();
        $coefC = Native::array($ffi, 'float', $coef, 4, 'coef');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_wagner36_temperature_f32($coefC, $tc, $pc, $p, $tLo, $tHi, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_100_temperature`; result in K. */
    public static function dippr100Temperature(array $c, float $y, float $tLo, float $tHi): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'double', $c, 5, 'c');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_100_temperature($cC, $y, $tLo, $tHi, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_100_temperature`; result in K. */
    public static function dippr100TemperatureF32(array $c, float $y, float $tLo, float $tHi): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'float', $c, 5, 'c');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_100_temperature_f32($cC, $y, $tLo, $tHi, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_101_temperature`; result in K. */
    public static function dippr101Temperature(array $c, float $y, float $tLo, float $tHi): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'double', $c, 5, 'c');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_101_temperature($cC, $y, $tLo, $tHi, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_101_temperature`; result in K. */
    public static function dippr101TemperatureF32(array $c, float $y, float $tLo, float $tHi): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'float', $c, 5, 'c');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_101_temperature_f32($cC, $y, $tLo, $tHi, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_102_temperature`; result in K. */
    public static function dippr102Temperature(array $c, float $y, float $tLo, float $tHi): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'double', $c, 4, 'c');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_102_temperature($cC, $y, $tLo, $tHi, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_102_temperature`; result in K. */
    public static function dippr102TemperatureF32(array $c, float $y, float $tLo, float $tHi): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'float', $c, 4, 'c');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_102_temperature_f32($cC, $y, $tLo, $tHi, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_104_temperature`; result in K. */
    public static function dippr104Temperature(array $c, float $y, float $tLo, float $tHi): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'double', $c, 5, 'c');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_104_temperature($cC, $y, $tLo, $tHi, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_104_temperature`; result in K. */
    public static function dippr104TemperatureF32(array $c, float $y, float $tLo, float $tHi): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'float', $c, 5, 'c');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_104_temperature_f32($cC, $y, $tLo, $tHi, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_105_temperature`; result in K. */
    public static function dippr105Temperature(array $c, float $y, float $tLo, float $tHi): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'double', $c, 4, 'c');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_105_temperature($cC, $y, $tLo, $tHi, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_105_temperature`; result in K. */
    public static function dippr105TemperatureF32(array $c, float $y, float $tLo, float $tHi): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'float', $c, 4, 'c');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_105_temperature_f32($cC, $y, $tLo, $tHi, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_106_temperature`; result in K. */
    public static function dippr106Temperature(array $c, float $tc, float $y, float $tLo, float $tHi): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'double', $c, 5, 'c');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_106_temperature($cC, $tc, $y, $tLo, $tHi, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_106_temperature`; result in K. */
    public static function dippr106TemperatureF32(array $c, float $tc, float $y, float $tLo, float $tHi): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'float', $c, 5, 'c');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_106_temperature_f32($cC, $tc, $y, $tLo, $tHi, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_107_temperature`; result in K. */
    public static function dippr107Temperature(array $c, float $y, float $tLo, float $tHi): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'double', $c, 5, 'c');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_107_temperature($cC, $y, $tLo, $tHi, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `dippr_107_temperature`; result in K. */
    public static function dippr107TemperatureF32(array $c, float $y, float $tLo, float $tHi): float
    {
        $ffi = Native::ffi();
        $cC = Native::array($ffi, 'float', $c, 5, 'c');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_dippr_107_temperature_f32($cC, $y, $tLo, $tHi, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `kay_tc`; result in the units of `tc`. */
    public static function kayTc(array $x, array $tc): float
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, null, 'x');
        $tcC = Native::array($ffi, 'double', $tc, null, 'tc');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_kay_tc($xC, count($x), $tcC, count($tc), $out, $detail), $detail);
        return $out[0];
    }

    /** Core `kay_tc`; result in the units of `tc`. */
    public static function kayTcF32(array $x, array $tc): float
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, null, 'x');
        $tcC = Native::array($ffi, 'float', $tc, null, 'tc');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_kay_tc_f32($xC, count($x), $tcC, count($tc), $out, $detail), $detail);
        return $out[0];
    }

    /** Core `kay_pc`; result in the units of `pc`. */
    public static function kayPc(array $x, array $pc): float
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, null, 'x');
        $pcC = Native::array($ffi, 'double', $pc, null, 'pc');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_kay_pc($xC, count($x), $pcC, count($pc), $out, $detail), $detail);
        return $out[0];
    }

    /** Core `kay_pc`; result in the units of `pc`. */
    public static function kayPcF32(array $x, array $pc): float
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, null, 'x');
        $pcC = Native::array($ffi, 'float', $pc, null, 'pc');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_kay_pc_f32($xC, count($x), $pcC, count($pc), $out, $detail), $detail);
        return $out[0];
    }

    /** Core `kay_omega`; result in the units of `omega`. */
    public static function kayOmega(array $x, array $omega): float
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, null, 'x');
        $omegaC = Native::array($ffi, 'double', $omega, null, 'omega');
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_kay_omega($xC, count($x), $omegaC, count($omega), $out, $detail), $detail);
        return $out[0];
    }

    /** Core `kay_omega`; result in the units of `omega`. */
    public static function kayOmegaF32(array $x, array $omega): float
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, null, 'x');
        $omegaC = Native::array($ffi, 'float', $omega, null, 'omega');
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_kay_omega_f32($xC, count($x), $omegaC, count($omega), $out, $detail), $detail);
        return $out[0];
    }

    /** Core `lorentz_sigma`; result in caller input units. */
    public static function lorentzSigma(float $sigmaI, float $sigmaJ): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lorentz_sigma($sigmaI, $sigmaJ, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `lorentz_sigma`; result in caller input units. */
    public static function lorentzSigmaF32(float $sigmaI, float $sigmaJ): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lorentz_sigma_f32($sigmaI, $sigmaJ, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `berthelot_epsilon`; result in caller input units. */
    public static function berthelotEpsilon(float $epsI, float $epsJ, float $kIj): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_berthelot_epsilon($epsI, $epsJ, $kIj, $out, $detail), $detail);
        return $out[0];
    }

    /** Core `berthelot_epsilon`; result in caller input units. */
    public static function berthelotEpsilonF32(float $epsI, float $epsJ, float $kIj): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_berthelot_epsilon_f32($epsI, $epsJ, $kIj, $out, $detail), $detail);
        return $out[0];
    }

    /** Returns a static zero-terminated text for the kind of a note, without units. */
    public static function noteText(int $note): string
    {
        $ffi = Native::ffi();
        return FFI::string($ffi->rm_chemprops_note_text($note));
    }

    /** Uncertain `cg_tc`; one measured number per input; result in K. */
    public static function cgTcU(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured', $sum);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_tc_u($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `cg_tc`; one measured number per input; result in K. */
    public static function cgTcUF32(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured_f32', $sum);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_tc_u_f32($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `cg_tc`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in K. */
    public static function cgTcPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 1, 'x');
        $uC = Native::array($ffi, 'double', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_tc_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `cg_tc`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in K. */
    public static function cgTcPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 1, 'x');
        $uC = Native::array($ffi, 'float', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_tc_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `cg_pc`; one measured number per input; result in Pa. */
    public static function cgPcU(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured', $sum);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_pc_u($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `cg_pc`; one measured number per input; result in Pa. */
    public static function cgPcUF32(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured_f32', $sum);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_pc_u_f32($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `cg_pc`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in Pa. */
    public static function cgPcPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 1, 'x');
        $uC = Native::array($ffi, 'double', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_pc_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `cg_pc`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in Pa. */
    public static function cgPcPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 1, 'x');
        $uC = Native::array($ffi, 'float', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_pc_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `cg_vc`; one measured number per input; result in m^3/mol. */
    public static function cgVcU(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured', $sum);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_vc_u($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `cg_vc`; one measured number per input; result in m^3/mol. */
    public static function cgVcUF32(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured_f32', $sum);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_vc_u_f32($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `cg_vc`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in m^3/mol. */
    public static function cgVcPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 1, 'x');
        $uC = Native::array($ffi, 'double', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_vc_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `cg_vc`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in m^3/mol. */
    public static function cgVcPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 1, 'x');
        $uC = Native::array($ffi, 'float', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_vc_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `cg_tb`; one measured number per input; result in K. */
    public static function cgTbU(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured', $sum);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_tb_u($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `cg_tb`; one measured number per input; result in K. */
    public static function cgTbUF32(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured_f32', $sum);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_tb_u_f32($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `cg_tb`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in K. */
    public static function cgTbPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 1, 'x');
        $uC = Native::array($ffi, 'double', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_tb_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `cg_tb`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in K. */
    public static function cgTbPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 1, 'x');
        $uC = Native::array($ffi, 'float', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_tb_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `cg_tm`; one measured number per input; result in K. */
    public static function cgTmU(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured', $sum);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_tm_u($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `cg_tm`; one measured number per input; result in K. */
    public static function cgTmUF32(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured_f32', $sum);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_tm_u_f32($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `cg_tm`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in K. */
    public static function cgTmPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 1, 'x');
        $uC = Native::array($ffi, 'double', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_tm_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `cg_tm`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in K. */
    public static function cgTmPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 1, 'x');
        $uC = Native::array($ffi, 'float', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_tm_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `cg_omega`; one measured number per input; result in dimensionless. */
    public static function cgOmegaU(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured', $sum);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_omega_u($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `cg_omega`; one measured number per input; result in dimensionless. */
    public static function cgOmegaUF32(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured_f32', $sum);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_omega_u_f32($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `cg_omega`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in dimensionless. */
    public static function cgOmegaPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 1, 'x');
        $uC = Native::array($ffi, 'double', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_omega_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `cg_omega`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in dimensionless. */
    public static function cgOmegaPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 1, 'x');
        $uC = Native::array($ffi, 'float', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_cg_omega_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `rackett_volume`; one measured number per input; result in m^3/mol. */
    public static function rackettVolumeU(Measured $tc, Measured $pc, Measured $zra, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured', $tc);
        $pcC = Native::measured($ffi, 'rm_measured', $pc);
        $zraC = Native::measured($ffi, 'rm_measured', $zra);
        $tC = Native::measured($ffi, 'rm_measured', $t);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_rackett_volume_u($tcC, $pcC, $zraC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `rackett_volume`; one measured number per input; result in m^3/mol. */
    public static function rackettVolumeUF32(Measured $tc, Measured $pc, Measured $zra, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured_f32', $tc);
        $pcC = Native::measured($ffi, 'rm_measured_f32', $pc);
        $zraC = Native::measured($ffi, 'rm_measured_f32', $zra);
        $tC = Native::measured($ffi, 'rm_measured_f32', $t);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_rackett_volume_u_f32($tcC, $pcC, $zraC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `rackett_volume`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in m^3/mol. */
    public static function rackettVolumePropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 4, 'x');
        $uC = Native::array($ffi, 'double', $u, 4, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 4 * 4, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[4]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_rackett_volume_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `rackett_volume`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in m^3/mol. */
    public static function rackettVolumePropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 4, 'x');
        $uC = Native::array($ffi, 'float', $u, 4, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 4 * 4, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[4]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_rackett_volume_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `rackett_volume_ref`; one measured number per input; result in m^3/mol. */
    public static function rackettVolumeRefU(Measured $tc, Measured $zra, Measured $tRef, Measured $vRef, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured', $tc);
        $zraC = Native::measured($ffi, 'rm_measured', $zra);
        $tRefC = Native::measured($ffi, 'rm_measured', $tRef);
        $vRefC = Native::measured($ffi, 'rm_measured', $vRef);
        $tC = Native::measured($ffi, 'rm_measured', $t);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_rackett_volume_ref_u($tcC, $zraC, $tRefC, $vRefC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `rackett_volume_ref`; one measured number per input; result in m^3/mol. */
    public static function rackettVolumeRefUF32(Measured $tc, Measured $zra, Measured $tRef, Measured $vRef, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured_f32', $tc);
        $zraC = Native::measured($ffi, 'rm_measured_f32', $zra);
        $tRefC = Native::measured($ffi, 'rm_measured_f32', $tRef);
        $vRefC = Native::measured($ffi, 'rm_measured_f32', $vRef);
        $tC = Native::measured($ffi, 'rm_measured_f32', $t);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_rackett_volume_ref_u_f32($tcC, $zraC, $tRefC, $vRefC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `rackett_volume_ref`; 5 values, 5 standard deviations, optional 5x5 row-major correlation, full gradient; result in m^3/mol. */
    public static function rackettVolumeRefPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 5, 'x');
        $uC = Native::array($ffi, 'double', $u, 5, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 5 * 5, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[5]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_rackett_volume_ref_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `rackett_volume_ref`; 5 values, 5 standard deviations, optional 5x5 row-major correlation, full gradient; result in m^3/mol. */
    public static function rackettVolumeRefPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 5, 'x');
        $uC = Native::array($ffi, 'float', $u, 5, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 5 * 5, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[5]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_rackett_volume_ref_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `costald_volume`; one measured number per input; result in m^3/mol. */
    public static function costaldVolumeU(Measured $tc, Measured $vStar, Measured $omega, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured', $tc);
        $vStarC = Native::measured($ffi, 'rm_measured', $vStar);
        $omegaC = Native::measured($ffi, 'rm_measured', $omega);
        $tC = Native::measured($ffi, 'rm_measured', $t);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_costald_volume_u($tcC, $vStarC, $omegaC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `costald_volume`; one measured number per input; result in m^3/mol. */
    public static function costaldVolumeUF32(Measured $tc, Measured $vStar, Measured $omega, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured_f32', $tc);
        $vStarC = Native::measured($ffi, 'rm_measured_f32', $vStar);
        $omegaC = Native::measured($ffi, 'rm_measured_f32', $omega);
        $tC = Native::measured($ffi, 'rm_measured_f32', $t);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_costald_volume_u_f32($tcC, $vStarC, $omegaC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `costald_volume`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in m^3/mol. */
    public static function costaldVolumePropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 4, 'x');
        $uC = Native::array($ffi, 'double', $u, 4, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 4 * 4, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[4]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_costald_volume_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `costald_volume`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in m^3/mol. */
    public static function costaldVolumePropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 4, 'x');
        $uC = Native::array($ffi, 'float', $u, 4, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 4 * 4, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[4]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_costald_volume_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `joback_tb`; one measured number per input; result in K. */
    public static function jobackTbU(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured', $sum);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_tb_u($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `joback_tb`; one measured number per input; result in K. */
    public static function jobackTbUF32(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured_f32', $sum);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_tb_u_f32($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `joback_tb`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in K. */
    public static function jobackTbPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 1, 'x');
        $uC = Native::array($ffi, 'double', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_tb_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `joback_tb`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in K. */
    public static function jobackTbPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 1, 'x');
        $uC = Native::array($ffi, 'float', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_tb_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `joback_tm`; one measured number per input; result in K. */
    public static function jobackTmU(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured', $sum);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_tm_u($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `joback_tm`; one measured number per input; result in K. */
    public static function jobackTmUF32(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured_f32', $sum);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_tm_u_f32($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `joback_tm`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in K. */
    public static function jobackTmPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 1, 'x');
        $uC = Native::array($ffi, 'double', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_tm_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `joback_tm`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in K. */
    public static function jobackTmPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 1, 'x');
        $uC = Native::array($ffi, 'float', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_tm_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `joback_tc`; one measured number per input; result in K. */
    public static function jobackTcU(Measured $tb, Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $tbC = Native::measured($ffi, 'rm_measured', $tb);
        $sumC = Native::measured($ffi, 'rm_measured', $sum);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_tc_u($tbC, $sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `joback_tc`; one measured number per input; result in K. */
    public static function jobackTcUF32(Measured $tb, Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $tbC = Native::measured($ffi, 'rm_measured_f32', $tb);
        $sumC = Native::measured($ffi, 'rm_measured_f32', $sum);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_tc_u_f32($tbC, $sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `joback_tc`; 2 values, 2 standard deviations, optional 2x2 row-major correlation, full gradient; result in K. */
    public static function jobackTcPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 2, 'x');
        $uC = Native::array($ffi, 'double', $u, 2, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 2 * 2, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[2]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_tc_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `joback_tc`; 2 values, 2 standard deviations, optional 2x2 row-major correlation, full gradient; result in K. */
    public static function jobackTcPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 2, 'x');
        $uC = Native::array($ffi, 'float', $u, 2, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 2 * 2, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[2]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_tc_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `joback_pc`; one measured number per input; result in Pa. */
    public static function jobackPcU(Measured $atoms, Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $atomsC = Native::measured($ffi, 'rm_measured', $atoms);
        $sumC = Native::measured($ffi, 'rm_measured', $sum);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_pc_u($atomsC, $sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `joback_pc`; one measured number per input; result in Pa. */
    public static function jobackPcUF32(Measured $atoms, Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $atomsC = Native::measured($ffi, 'rm_measured_f32', $atoms);
        $sumC = Native::measured($ffi, 'rm_measured_f32', $sum);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_pc_u_f32($atomsC, $sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `joback_pc`; 2 values, 2 standard deviations, optional 2x2 row-major correlation, full gradient; result in Pa. */
    public static function jobackPcPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 2, 'x');
        $uC = Native::array($ffi, 'double', $u, 2, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 2 * 2, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[2]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_pc_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `joback_pc`; 2 values, 2 standard deviations, optional 2x2 row-major correlation, full gradient; result in Pa. */
    public static function jobackPcPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 2, 'x');
        $uC = Native::array($ffi, 'float', $u, 2, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 2 * 2, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[2]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_pc_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `joback_vc`; one measured number per input; result in m^3/mol. */
    public static function jobackVcU(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured', $sum);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_vc_u($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `joback_vc`; one measured number per input; result in m^3/mol. */
    public static function jobackVcUF32(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured_f32', $sum);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_vc_u_f32($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `joback_vc`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in m^3/mol. */
    public static function jobackVcPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 1, 'x');
        $uC = Native::array($ffi, 'double', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_vc_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `joback_vc`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in m^3/mol. */
    public static function jobackVcPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 1, 'x');
        $uC = Native::array($ffi, 'float', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_vc_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `joback_hf`; one measured number per input; result in J/mol. */
    public static function jobackHfU(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured', $sum);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_hf_u($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `joback_hf`; one measured number per input; result in J/mol. */
    public static function jobackHfUF32(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured_f32', $sum);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_hf_u_f32($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `joback_hf`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in J/mol. */
    public static function jobackHfPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 1, 'x');
        $uC = Native::array($ffi, 'double', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_hf_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `joback_hf`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in J/mol. */
    public static function jobackHfPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 1, 'x');
        $uC = Native::array($ffi, 'float', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_hf_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `joback_gf`; one measured number per input; result in J/mol. */
    public static function jobackGfU(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured', $sum);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_gf_u($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `joback_gf`; one measured number per input; result in J/mol. */
    public static function jobackGfUF32(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured_f32', $sum);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_gf_u_f32($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `joback_gf`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in J/mol. */
    public static function jobackGfPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 1, 'x');
        $uC = Native::array($ffi, 'double', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_gf_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `joback_gf`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in J/mol. */
    public static function jobackGfPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 1, 'x');
        $uC = Native::array($ffi, 'float', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_gf_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `joback_hvap`; one measured number per input; result in J/mol. */
    public static function jobackHvapU(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured', $sum);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_hvap_u($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `joback_hvap`; one measured number per input; result in J/mol. */
    public static function jobackHvapUF32(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured_f32', $sum);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_hvap_u_f32($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `joback_hvap`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in J/mol. */
    public static function jobackHvapPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 1, 'x');
        $uC = Native::array($ffi, 'double', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_hvap_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `joback_hvap`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in J/mol. */
    public static function jobackHvapPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 1, 'x');
        $uC = Native::array($ffi, 'float', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_hvap_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `joback_hfus`; one measured number per input; result in J/mol. */
    public static function jobackHfusU(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured', $sum);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_hfus_u($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `joback_hfus`; one measured number per input; result in J/mol. */
    public static function jobackHfusUF32(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured_f32', $sum);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_hfus_u_f32($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `joback_hfus`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in J/mol. */
    public static function jobackHfusPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 1, 'x');
        $uC = Native::array($ffi, 'double', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_hfus_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `joback_hfus`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in J/mol. */
    public static function jobackHfusPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 1, 'x');
        $uC = Native::array($ffi, 'float', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_joback_hfus_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `lydersen_tc`; one measured number per input; result in K. */
    public static function lydersenTcU(Measured $tb, Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $tbC = Native::measured($ffi, 'rm_measured', $tb);
        $sumC = Native::measured($ffi, 'rm_measured', $sum);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lydersen_tc_u($tbC, $sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `lydersen_tc`; one measured number per input; result in K. */
    public static function lydersenTcUF32(Measured $tb, Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $tbC = Native::measured($ffi, 'rm_measured_f32', $tb);
        $sumC = Native::measured($ffi, 'rm_measured_f32', $sum);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lydersen_tc_u_f32($tbC, $sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `lydersen_tc`; 2 values, 2 standard deviations, optional 2x2 row-major correlation, full gradient; result in K. */
    public static function lydersenTcPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 2, 'x');
        $uC = Native::array($ffi, 'double', $u, 2, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 2 * 2, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[2]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lydersen_tc_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `lydersen_tc`; 2 values, 2 standard deviations, optional 2x2 row-major correlation, full gradient; result in K. */
    public static function lydersenTcPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 2, 'x');
        $uC = Native::array($ffi, 'float', $u, 2, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 2 * 2, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[2]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lydersen_tc_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `lydersen_pc`; one measured number per input; result in Pa. */
    public static function lydersenPcU(Measured $mw, Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $mwC = Native::measured($ffi, 'rm_measured', $mw);
        $sumC = Native::measured($ffi, 'rm_measured', $sum);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lydersen_pc_u($mwC, $sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `lydersen_pc`; one measured number per input; result in Pa. */
    public static function lydersenPcUF32(Measured $mw, Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $mwC = Native::measured($ffi, 'rm_measured_f32', $mw);
        $sumC = Native::measured($ffi, 'rm_measured_f32', $sum);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lydersen_pc_u_f32($mwC, $sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `lydersen_pc`; 2 values, 2 standard deviations, optional 2x2 row-major correlation, full gradient; result in Pa. */
    public static function lydersenPcPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 2, 'x');
        $uC = Native::array($ffi, 'double', $u, 2, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 2 * 2, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[2]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lydersen_pc_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `lydersen_pc`; 2 values, 2 standard deviations, optional 2x2 row-major correlation, full gradient; result in Pa. */
    public static function lydersenPcPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 2, 'x');
        $uC = Native::array($ffi, 'float', $u, 2, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 2 * 2, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[2]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lydersen_pc_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `lydersen_vc`; one measured number per input; result in m^3/mol. */
    public static function lydersenVcU(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured', $sum);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lydersen_vc_u($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `lydersen_vc`; one measured number per input; result in m^3/mol. */
    public static function lydersenVcUF32(Measured $sum): MeasuredResult
    {
        $ffi = Native::ffi();
        $sumC = Native::measured($ffi, 'rm_measured_f32', $sum);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lydersen_vc_u_f32($sumC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `lydersen_vc`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in m^3/mol. */
    public static function lydersenVcPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 1, 'x');
        $uC = Native::array($ffi, 'double', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lydersen_vc_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `lydersen_vc`; 1 values, 1 standard deviations, optional 1x1 row-major correlation, full gradient; result in m^3/mol. */
    public static function lydersenVcPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 1, 'x');
        $uC = Native::array($ffi, 'float', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lydersen_vc_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `letsou_stiel_viscosity`; one measured number per input; result in Pa s. */
    public static function letsouStielViscosityU(Measured $tc, Measured $pc, Measured $omega, Measured $mw, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured', $tc);
        $pcC = Native::measured($ffi, 'rm_measured', $pc);
        $omegaC = Native::measured($ffi, 'rm_measured', $omega);
        $mwC = Native::measured($ffi, 'rm_measured', $mw);
        $tC = Native::measured($ffi, 'rm_measured', $t);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_letsou_stiel_viscosity_u($tcC, $pcC, $omegaC, $mwC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `letsou_stiel_viscosity`; one measured number per input; result in Pa s. */
    public static function letsouStielViscosityUF32(Measured $tc, Measured $pc, Measured $omega, Measured $mw, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured_f32', $tc);
        $pcC = Native::measured($ffi, 'rm_measured_f32', $pc);
        $omegaC = Native::measured($ffi, 'rm_measured_f32', $omega);
        $mwC = Native::measured($ffi, 'rm_measured_f32', $mw);
        $tC = Native::measured($ffi, 'rm_measured_f32', $t);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_letsou_stiel_viscosity_u_f32($tcC, $pcC, $omegaC, $mwC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `letsou_stiel_viscosity`; 5 values, 5 standard deviations, optional 5x5 row-major correlation, full gradient; result in Pa s. */
    public static function letsouStielViscosityPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 5, 'x');
        $uC = Native::array($ffi, 'double', $u, 5, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 5 * 5, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[5]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_letsou_stiel_viscosity_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `letsou_stiel_viscosity`; 5 values, 5 standard deviations, optional 5x5 row-major correlation, full gradient; result in Pa s. */
    public static function letsouStielViscosityPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 5, 'x');
        $uC = Native::array($ffi, 'float', $u, 5, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 5 * 5, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[5]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_letsou_stiel_viscosity_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `chapman_enskog_viscosity`; one measured number per input; result in Pa s. */
    public static function chapmanEnskogViscosityU(Measured $mw, Measured $sigma, Measured $epsK, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $mwC = Native::measured($ffi, 'rm_measured', $mw);
        $sigmaC = Native::measured($ffi, 'rm_measured', $sigma);
        $epsKC = Native::measured($ffi, 'rm_measured', $epsK);
        $tC = Native::measured($ffi, 'rm_measured', $t);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_chapman_enskog_viscosity_u($mwC, $sigmaC, $epsKC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `chapman_enskog_viscosity`; one measured number per input; result in Pa s. */
    public static function chapmanEnskogViscosityUF32(Measured $mw, Measured $sigma, Measured $epsK, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $mwC = Native::measured($ffi, 'rm_measured_f32', $mw);
        $sigmaC = Native::measured($ffi, 'rm_measured_f32', $sigma);
        $epsKC = Native::measured($ffi, 'rm_measured_f32', $epsK);
        $tC = Native::measured($ffi, 'rm_measured_f32', $t);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_chapman_enskog_viscosity_u_f32($mwC, $sigmaC, $epsKC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `chapman_enskog_viscosity`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in Pa s. */
    public static function chapmanEnskogViscosityPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 4, 'x');
        $uC = Native::array($ffi, 'double', $u, 4, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 4 * 4, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[4]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_chapman_enskog_viscosity_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `chapman_enskog_viscosity`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in Pa s. */
    public static function chapmanEnskogViscosityPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 4, 'x');
        $uC = Native::array($ffi, 'float', $u, 4, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 4 * 4, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[4]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_chapman_enskog_viscosity_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `sato_riedel_conductivity`; one measured number per input; result in W/(m K). */
    public static function satoRiedelConductivityU(Measured $tc, Measured $tb, Measured $mw, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured', $tc);
        $tbC = Native::measured($ffi, 'rm_measured', $tb);
        $mwC = Native::measured($ffi, 'rm_measured', $mw);
        $tC = Native::measured($ffi, 'rm_measured', $t);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_sato_riedel_conductivity_u($tcC, $tbC, $mwC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `sato_riedel_conductivity`; one measured number per input; result in W/(m K). */
    public static function satoRiedelConductivityUF32(Measured $tc, Measured $tb, Measured $mw, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured_f32', $tc);
        $tbC = Native::measured($ffi, 'rm_measured_f32', $tb);
        $mwC = Native::measured($ffi, 'rm_measured_f32', $mw);
        $tC = Native::measured($ffi, 'rm_measured_f32', $t);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_sato_riedel_conductivity_u_f32($tcC, $tbC, $mwC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `sato_riedel_conductivity`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in W/(m K). */
    public static function satoRiedelConductivityPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 4, 'x');
        $uC = Native::array($ffi, 'double', $u, 4, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 4 * 4, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[4]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_sato_riedel_conductivity_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `sato_riedel_conductivity`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in W/(m K). */
    public static function satoRiedelConductivityPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 4, 'x');
        $uC = Native::array($ffi, 'float', $u, 4, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 4 * 4, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[4]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_sato_riedel_conductivity_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `eucken_conductivity`; one measured number per input; result in W/(m K). */
    public static function euckenConductivityU(Measured $mw, Measured $cv, Measured $eta): MeasuredResult
    {
        $ffi = Native::ffi();
        $mwC = Native::measured($ffi, 'rm_measured', $mw);
        $cvC = Native::measured($ffi, 'rm_measured', $cv);
        $etaC = Native::measured($ffi, 'rm_measured', $eta);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_eucken_conductivity_u($mwC, $cvC, $etaC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `eucken_conductivity`; one measured number per input; result in W/(m K). */
    public static function euckenConductivityUF32(Measured $mw, Measured $cv, Measured $eta): MeasuredResult
    {
        $ffi = Native::ffi();
        $mwC = Native::measured($ffi, 'rm_measured_f32', $mw);
        $cvC = Native::measured($ffi, 'rm_measured_f32', $cv);
        $etaC = Native::measured($ffi, 'rm_measured_f32', $eta);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_eucken_conductivity_u_f32($mwC, $cvC, $etaC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `eucken_conductivity`; 3 values, 3 standard deviations, optional 3x3 row-major correlation, full gradient; result in W/(m K). */
    public static function euckenConductivityPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 3, 'x');
        $uC = Native::array($ffi, 'double', $u, 3, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 3 * 3, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[3]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_eucken_conductivity_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `eucken_conductivity`; 3 values, 3 standard deviations, optional 3x3 row-major correlation, full gradient; result in W/(m K). */
    public static function euckenConductivityPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 3, 'x');
        $uC = Native::array($ffi, 'float', $u, 3, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 3 * 3, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[3]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_eucken_conductivity_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `eucken_modified_conductivity`; one measured number per input; result in W/(m K). */
    public static function euckenModifiedConductivityU(Measured $mw, Measured $cv, Measured $eta): MeasuredResult
    {
        $ffi = Native::ffi();
        $mwC = Native::measured($ffi, 'rm_measured', $mw);
        $cvC = Native::measured($ffi, 'rm_measured', $cv);
        $etaC = Native::measured($ffi, 'rm_measured', $eta);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_eucken_modified_conductivity_u($mwC, $cvC, $etaC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `eucken_modified_conductivity`; one measured number per input; result in W/(m K). */
    public static function euckenModifiedConductivityUF32(Measured $mw, Measured $cv, Measured $eta): MeasuredResult
    {
        $ffi = Native::ffi();
        $mwC = Native::measured($ffi, 'rm_measured_f32', $mw);
        $cvC = Native::measured($ffi, 'rm_measured_f32', $cv);
        $etaC = Native::measured($ffi, 'rm_measured_f32', $eta);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_eucken_modified_conductivity_u_f32($mwC, $cvC, $etaC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `eucken_modified_conductivity`; 3 values, 3 standard deviations, optional 3x3 row-major correlation, full gradient; result in W/(m K). */
    public static function euckenModifiedConductivityPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 3, 'x');
        $uC = Native::array($ffi, 'double', $u, 3, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 3 * 3, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[3]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_eucken_modified_conductivity_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `eucken_modified_conductivity`; 3 values, 3 standard deviations, optional 3x3 row-major correlation, full gradient; result in W/(m K). */
    public static function euckenModifiedConductivityPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 3, 'x');
        $uC = Native::array($ffi, 'float', $u, 3, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 3 * 3, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[3]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_eucken_modified_conductivity_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `antoine_pressure`; one measured number per input; result in Pa. */
    public static function antoinePressureU(Measured $a, Measured $b, Measured $c, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $aC = Native::measured($ffi, 'rm_measured', $a);
        $bC = Native::measured($ffi, 'rm_measured', $b);
        $cC = Native::measured($ffi, 'rm_measured', $c);
        $tC = Native::measured($ffi, 'rm_measured', $t);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_antoine_pressure_u($aC, $bC, $cC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `antoine_pressure`; one measured number per input; result in Pa. */
    public static function antoinePressureUF32(Measured $a, Measured $b, Measured $c, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $aC = Native::measured($ffi, 'rm_measured_f32', $a);
        $bC = Native::measured($ffi, 'rm_measured_f32', $b);
        $cC = Native::measured($ffi, 'rm_measured_f32', $c);
        $tC = Native::measured($ffi, 'rm_measured_f32', $t);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_antoine_pressure_u_f32($aC, $bC, $cC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `antoine_pressure`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in Pa. */
    public static function antoinePressurePropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 4, 'x');
        $uC = Native::array($ffi, 'double', $u, 4, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 4 * 4, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[4]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_antoine_pressure_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `antoine_pressure`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in Pa. */
    public static function antoinePressurePropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 4, 'x');
        $uC = Native::array($ffi, 'float', $u, 4, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 4 * 4, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[4]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_antoine_pressure_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `antoine_temperature`; one measured number per input; result in K. */
    public static function antoineTemperatureU(Measured $a, Measured $b, Measured $c, Measured $p): MeasuredResult
    {
        $ffi = Native::ffi();
        $aC = Native::measured($ffi, 'rm_measured', $a);
        $bC = Native::measured($ffi, 'rm_measured', $b);
        $cC = Native::measured($ffi, 'rm_measured', $c);
        $pC = Native::measured($ffi, 'rm_measured', $p);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_antoine_temperature_u($aC, $bC, $cC, $pC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `antoine_temperature`; one measured number per input; result in K. */
    public static function antoineTemperatureUF32(Measured $a, Measured $b, Measured $c, Measured $p): MeasuredResult
    {
        $ffi = Native::ffi();
        $aC = Native::measured($ffi, 'rm_measured_f32', $a);
        $bC = Native::measured($ffi, 'rm_measured_f32', $b);
        $cC = Native::measured($ffi, 'rm_measured_f32', $c);
        $pC = Native::measured($ffi, 'rm_measured_f32', $p);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_antoine_temperature_u_f32($aC, $bC, $cC, $pC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `antoine_temperature`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in K. */
    public static function antoineTemperaturePropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 4, 'x');
        $uC = Native::array($ffi, 'double', $u, 4, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 4 * 4, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[4]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_antoine_temperature_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `antoine_temperature`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in K. */
    public static function antoineTemperaturePropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 4, 'x');
        $uC = Native::array($ffi, 'float', $u, 4, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 4 * 4, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[4]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_antoine_temperature_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `lee_kesler_pressure`; one measured number per input; result in Pa. */
    public static function leeKeslerPressureU(Measured $tc, Measured $pc, Measured $omega, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured', $tc);
        $pcC = Native::measured($ffi, 'rm_measured', $pc);
        $omegaC = Native::measured($ffi, 'rm_measured', $omega);
        $tC = Native::measured($ffi, 'rm_measured', $t);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lee_kesler_pressure_u($tcC, $pcC, $omegaC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `lee_kesler_pressure`; one measured number per input; result in Pa. */
    public static function leeKeslerPressureUF32(Measured $tc, Measured $pc, Measured $omega, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured_f32', $tc);
        $pcC = Native::measured($ffi, 'rm_measured_f32', $pc);
        $omegaC = Native::measured($ffi, 'rm_measured_f32', $omega);
        $tC = Native::measured($ffi, 'rm_measured_f32', $t);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lee_kesler_pressure_u_f32($tcC, $pcC, $omegaC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `lee_kesler_pressure`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in Pa. */
    public static function leeKeslerPressurePropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 4, 'x');
        $uC = Native::array($ffi, 'double', $u, 4, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 4 * 4, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[4]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lee_kesler_pressure_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `lee_kesler_pressure`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in Pa. */
    public static function leeKeslerPressurePropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 4, 'x');
        $uC = Native::array($ffi, 'float', $u, 4, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 4 * 4, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[4]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lee_kesler_pressure_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `ambrose_walton_pressure`; one measured number per input; result in Pa. */
    public static function ambroseWaltonPressureU(Measured $tc, Measured $pc, Measured $omega, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured', $tc);
        $pcC = Native::measured($ffi, 'rm_measured', $pc);
        $omegaC = Native::measured($ffi, 'rm_measured', $omega);
        $tC = Native::measured($ffi, 'rm_measured', $t);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_ambrose_walton_pressure_u($tcC, $pcC, $omegaC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `ambrose_walton_pressure`; one measured number per input; result in Pa. */
    public static function ambroseWaltonPressureUF32(Measured $tc, Measured $pc, Measured $omega, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured_f32', $tc);
        $pcC = Native::measured($ffi, 'rm_measured_f32', $pc);
        $omegaC = Native::measured($ffi, 'rm_measured_f32', $omega);
        $tC = Native::measured($ffi, 'rm_measured_f32', $t);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_ambrose_walton_pressure_u_f32($tcC, $pcC, $omegaC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `ambrose_walton_pressure`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in Pa. */
    public static function ambroseWaltonPressurePropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 4, 'x');
        $uC = Native::array($ffi, 'double', $u, 4, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 4 * 4, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[4]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_ambrose_walton_pressure_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `ambrose_walton_pressure`; 4 values, 4 standard deviations, optional 4x4 row-major correlation, full gradient; result in Pa. */
    public static function ambroseWaltonPressurePropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 4, 'x');
        $uC = Native::array($ffi, 'float', $u, 4, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 4 * 4, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[4]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_ambrose_walton_pressure_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `acentric_factor`; one measured number per input; result dimensionless. */
    public static function acentricFactorU(Measured $pc, Measured $psat): MeasuredResult
    {
        $ffi = Native::ffi();
        $pcC = Native::measured($ffi, 'rm_measured', $pc);
        $psatC = Native::measured($ffi, 'rm_measured', $psat);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_acentric_factor_u($pcC, $psatC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `acentric_factor`; one measured number per input; result dimensionless. */
    public static function acentricFactorUF32(Measured $pc, Measured $psat): MeasuredResult
    {
        $ffi = Native::ffi();
        $pcC = Native::measured($ffi, 'rm_measured_f32', $pc);
        $psatC = Native::measured($ffi, 'rm_measured_f32', $psat);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_acentric_factor_u_f32($pcC, $psatC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `acentric_factor`; 2 values, 2 standard deviations, optional 2x2 row-major correlation, full gradient; result dimensionless. */
    public static function acentricFactorPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 2, 'x');
        $uC = Native::array($ffi, 'double', $u, 2, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 2 * 2, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[2]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_acentric_factor_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `acentric_factor`; 2 values, 2 standard deviations, optional 2x2 row-major correlation, full gradient; result dimensionless. */
    public static function acentricFactorPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 2, 'x');
        $uC = Native::array($ffi, 'float', $u, 2, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 2 * 2, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[2]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_acentric_factor_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `lee_kesler_acentric`; one measured number per input; result dimensionless. */
    public static function leeKeslerAcentricU(Measured $tc, Measured $pc, Measured $tb): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured', $tc);
        $pcC = Native::measured($ffi, 'rm_measured', $pc);
        $tbC = Native::measured($ffi, 'rm_measured', $tb);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lee_kesler_acentric_u($tcC, $pcC, $tbC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `lee_kesler_acentric`; one measured number per input; result dimensionless. */
    public static function leeKeslerAcentricUF32(Measured $tc, Measured $pc, Measured $tb): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured_f32', $tc);
        $pcC = Native::measured($ffi, 'rm_measured_f32', $pc);
        $tbC = Native::measured($ffi, 'rm_measured_f32', $tb);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lee_kesler_acentric_u_f32($tcC, $pcC, $tbC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `lee_kesler_acentric`; 3 values, 3 standard deviations, optional 3x3 row-major correlation, full gradient; result dimensionless. */
    public static function leeKeslerAcentricPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 3, 'x');
        $uC = Native::array($ffi, 'double', $u, 3, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 3 * 3, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[3]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lee_kesler_acentric_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `lee_kesler_acentric`; 3 values, 3 standard deviations, optional 3x3 row-major correlation, full gradient; result dimensionless. */
    public static function leeKeslerAcentricPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 3, 'x');
        $uC = Native::array($ffi, 'float', $u, 3, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 3 * 3, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[3]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lee_kesler_acentric_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `watson_enthalpy`; one measured number per input; result in the unit of `h_ref`. */
    public static function watsonEnthalpyU(Measured $tc, Measured $tRef, Measured $hRef, Measured $n, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured', $tc);
        $tRefC = Native::measured($ffi, 'rm_measured', $tRef);
        $hRefC = Native::measured($ffi, 'rm_measured', $hRef);
        $nC = Native::measured($ffi, 'rm_measured', $n);
        $tC = Native::measured($ffi, 'rm_measured', $t);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_watson_enthalpy_u($tcC, $tRefC, $hRefC, $nC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `watson_enthalpy`; one measured number per input; result in the unit of `h_ref`. */
    public static function watsonEnthalpyUF32(Measured $tc, Measured $tRef, Measured $hRef, Measured $n, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured_f32', $tc);
        $tRefC = Native::measured($ffi, 'rm_measured_f32', $tRef);
        $hRefC = Native::measured($ffi, 'rm_measured_f32', $hRef);
        $nC = Native::measured($ffi, 'rm_measured_f32', $n);
        $tC = Native::measured($ffi, 'rm_measured_f32', $t);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_watson_enthalpy_u_f32($tcC, $tRefC, $hRefC, $nC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `watson_enthalpy`; 5 values, 5 standard deviations, optional 5x5 row-major correlation, full gradient; result in the unit of `h_ref`. */
    public static function watsonEnthalpyPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 5, 'x');
        $uC = Native::array($ffi, 'double', $u, 5, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 5 * 5, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[5]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_watson_enthalpy_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `watson_enthalpy`; 5 values, 5 standard deviations, optional 5x5 row-major correlation, full gradient; result in the unit of `h_ref`. */
    public static function watsonEnthalpyPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 5, 'x');
        $uC = Native::array($ffi, 'float', $u, 5, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 5 * 5, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[5]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_watson_enthalpy_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `pitzer_enthalpy`; one measured number per input; result in J/mol. */
    public static function pitzerEnthalpyU(Measured $tc, Measured $omega, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured', $tc);
        $omegaC = Native::measured($ffi, 'rm_measured', $omega);
        $tC = Native::measured($ffi, 'rm_measured', $t);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_pitzer_enthalpy_u($tcC, $omegaC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `pitzer_enthalpy`; one measured number per input; result in J/mol. */
    public static function pitzerEnthalpyUF32(Measured $tc, Measured $omega, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured_f32', $tc);
        $omegaC = Native::measured($ffi, 'rm_measured_f32', $omega);
        $tC = Native::measured($ffi, 'rm_measured_f32', $t);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_pitzer_enthalpy_u_f32($tcC, $omegaC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `pitzer_enthalpy`; 3 values, 3 standard deviations, optional 3x3 row-major correlation, full gradient; result in J/mol. */
    public static function pitzerEnthalpyPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 3, 'x');
        $uC = Native::array($ffi, 'double', $u, 3, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 3 * 3, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[3]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_pitzer_enthalpy_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `pitzer_enthalpy`; 3 values, 3 standard deviations, optional 3x3 row-major correlation, full gradient; result in J/mol. */
    public static function pitzerEnthalpyPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 3, 'x');
        $uC = Native::array($ffi, 'float', $u, 3, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 3 * 3, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[3]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_pitzer_enthalpy_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `riedel_enthalpy`; one measured number per input; result in J/mol. */
    public static function riedelEnthalpyU(Measured $tc, Measured $pc, Measured $tb): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured', $tc);
        $pcC = Native::measured($ffi, 'rm_measured', $pc);
        $tbC = Native::measured($ffi, 'rm_measured', $tb);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_riedel_enthalpy_u($tcC, $pcC, $tbC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `riedel_enthalpy`; one measured number per input; result in J/mol. */
    public static function riedelEnthalpyUF32(Measured $tc, Measured $pc, Measured $tb): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured_f32', $tc);
        $pcC = Native::measured($ffi, 'rm_measured_f32', $pc);
        $tbC = Native::measured($ffi, 'rm_measured_f32', $tb);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_riedel_enthalpy_u_f32($tcC, $pcC, $tbC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `riedel_enthalpy`; 3 values, 3 standard deviations, optional 3x3 row-major correlation, full gradient; result in J/mol. */
    public static function riedelEnthalpyPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 3, 'x');
        $uC = Native::array($ffi, 'double', $u, 3, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 3 * 3, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[3]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_riedel_enthalpy_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `riedel_enthalpy`; 3 values, 3 standard deviations, optional 3x3 row-major correlation, full gradient; result in J/mol. */
    public static function riedelEnthalpyPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 3, 'x');
        $uC = Native::array($ffi, 'float', $u, 3, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 3 * 3, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[3]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_riedel_enthalpy_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `chen_enthalpy`; one measured number per input; result in J/mol. */
    public static function chenEnthalpyU(Measured $tc, Measured $pc, Measured $tb): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured', $tc);
        $pcC = Native::measured($ffi, 'rm_measured', $pc);
        $tbC = Native::measured($ffi, 'rm_measured', $tb);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_chen_enthalpy_u($tcC, $pcC, $tbC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `chen_enthalpy`; one measured number per input; result in J/mol. */
    public static function chenEnthalpyUF32(Measured $tc, Measured $pc, Measured $tb): MeasuredResult
    {
        $ffi = Native::ffi();
        $tcC = Native::measured($ffi, 'rm_measured_f32', $tc);
        $pcC = Native::measured($ffi, 'rm_measured_f32', $pc);
        $tbC = Native::measured($ffi, 'rm_measured_f32', $tb);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_chen_enthalpy_u_f32($tcC, $pcC, $tbC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `chen_enthalpy`; 3 values, 3 standard deviations, optional 3x3 row-major correlation, full gradient; result in J/mol. */
    public static function chenEnthalpyPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 3, 'x');
        $uC = Native::array($ffi, 'double', $u, 3, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 3 * 3, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[3]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_chen_enthalpy_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `chen_enthalpy`; 3 values, 3 standard deviations, optional 3x3 row-major correlation, full gradient; result in J/mol. */
    public static function chenEnthalpyPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 3, 'x');
        $uC = Native::array($ffi, 'float', $u, 3, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 3 * 3, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[3]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_chen_enthalpy_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `lorentz_sigma`; one measured number per input; result in caller input units. */
    public static function lorentzSigmaU(Measured $sigmaI, Measured $sigmaJ): MeasuredResult
    {
        $ffi = Native::ffi();
        $sigmaIC = Native::measured($ffi, 'rm_measured', $sigmaI);
        $sigmaJC = Native::measured($ffi, 'rm_measured', $sigmaJ);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lorentz_sigma_u($sigmaIC, $sigmaJC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `lorentz_sigma`; one measured number per input; result in caller input units. */
    public static function lorentzSigmaUF32(Measured $sigmaI, Measured $sigmaJ): MeasuredResult
    {
        $ffi = Native::ffi();
        $sigmaIC = Native::measured($ffi, 'rm_measured_f32', $sigmaI);
        $sigmaJC = Native::measured($ffi, 'rm_measured_f32', $sigmaJ);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lorentz_sigma_u_f32($sigmaIC, $sigmaJC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `lorentz_sigma`; 2 values, 2 standard deviations, optional 2x2 row-major correlation, full gradient; result in caller input units. */
    public static function lorentzSigmaPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 2, 'x');
        $uC = Native::array($ffi, 'double', $u, 2, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 2 * 2, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[2]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lorentz_sigma_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `lorentz_sigma`; 2 values, 2 standard deviations, optional 2x2 row-major correlation, full gradient; result in caller input units. */
    public static function lorentzSigmaPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 2, 'x');
        $uC = Native::array($ffi, 'float', $u, 2, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 2 * 2, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[2]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_lorentz_sigma_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `berthelot_epsilon`; one measured number per input; result in caller input units. */
    public static function berthelotEpsilonU(Measured $epsI, Measured $epsJ, Measured $kIj): MeasuredResult
    {
        $ffi = Native::ffi();
        $epsIC = Native::measured($ffi, 'rm_measured', $epsI);
        $epsJC = Native::measured($ffi, 'rm_measured', $epsJ);
        $kIjC = Native::measured($ffi, 'rm_measured', $kIj);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_berthelot_epsilon_u($epsIC, $epsJC, $kIjC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `berthelot_epsilon`; one measured number per input; result in caller input units. */
    public static function berthelotEpsilonUF32(Measured $epsI, Measured $epsJ, Measured $kIj): MeasuredResult
    {
        $ffi = Native::ffi();
        $epsIC = Native::measured($ffi, 'rm_measured_f32', $epsI);
        $epsJC = Native::measured($ffi, 'rm_measured_f32', $epsJ);
        $kIjC = Native::measured($ffi, 'rm_measured_f32', $kIj);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_berthelot_epsilon_u_f32($epsIC, $epsJC, $kIjC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `berthelot_epsilon`; 3 values, 3 standard deviations, optional 3x3 row-major correlation, full gradient; result in caller input units. */
    public static function berthelotEpsilonPropagate(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'double', $x, 3, 'x');
        $uC = Native::array($ffi, 'double', $u, 3, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 3 * 3, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[3]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_berthelot_epsilon_propagate($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `berthelot_epsilon`; 3 values, 3 standard deviations, optional 3x3 row-major correlation, full gradient; result in caller input units. */
    public static function berthelotEpsilonPropagateF32(array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $xC = Native::array($ffi, 'float', $x, 3, 'x');
        $uC = Native::array($ffi, 'float', $u, 3, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 3 * 3, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[3]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_berthelot_epsilon_propagate_f32($xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Uncertain `record_eval`; one measured temperature; result in the unit of the record form. */
    public static function recordEvalU(Record $record, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $recordC = Native::record($ffi, $record);
        $tC = Native::measured($ffi, 'rm_measured', $t);
        $out = $ffi->new('rm_measured_out[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_record_eval_u($recordC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Uncertain `record_eval`; one measured temperature; result in the unit of the record form. */
    public static function recordEvalUF32(Record $record, Measured $t): MeasuredResult
    {
        $ffi = Native::ffi();
        $recordC = Native::record($ffi, $record);
        $tC = Native::measured($ffi, 'rm_measured_f32', $t);
        $out = $ffi->new('rm_measured_out_f32[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_record_eval_u_f32($recordC, $tC, $out, $detail), $detail);
        return Native::measuredOut($out[0]);
    }

    /** Propagation of `record_eval`; 1 value, 1 standard deviation, optional 1x1 correlation, full gradient; result in the unit of the record form. */
    public static function recordEvalPropagate(Record $record, array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $recordC = Native::record($ffi, $record);
        $xC = Native::array($ffi, 'double', $x, 1, 'x');
        $uC = Native::array($ffi, 'double', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'double', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out[1]');
        $gradient = $ffi->new('double[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_record_eval_propagate($recordC, $xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }

    /** Propagation of `record_eval`; 1 value, 1 standard deviation, optional 1x1 correlation, full gradient; result in the unit of the record form. */
    public static function recordEvalPropagateF32(Record $record, array $x, array $u, ?array $r = null): Propagated
    {
        $ffi = Native::ffi();
        $recordC = Native::record($ffi, $record);
        $xC = Native::array($ffi, 'float', $x, 1, 'x');
        $uC = Native::array($ffi, 'float', $u, 1, 'u');
        $rC = $r === null ? null : Native::array($ffi, 'float', $r, 1 * 1, 'r');
        $out = $ffi->new('rm_measured_out_f32[1]');
        $gradient = $ffi->new('float[1]');
        $detail = $ffi->new('RmChempropsErrorDetail[1]');
        Native::check($ffi->rm_chemprops_record_eval_propagate_f32($recordC, $xC, $uC, $rC, $out, $gradient, $detail), $detail);
        return new Propagated(Native::measuredOut($out[0]), Native::list($gradient));
    }
}
