<?php
// DO NOT EDIT: made by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\PlatesShells;

use FFI;

/** Static calls of the C library, one method for each C function. */
final class PlatesShells
{
    /** The deflection, slope, moments and shear of a solid round plate under a uniform pressure. (C function `rm_platesshells_circular_uniform`) */
    public static function circularUniform(Plate $plate, Edge $edge, float $a, float $q, float $r): Result5
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate');
        $out = $ffi->new('RmPlatesshellsResult5');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_circular_uniform(FFI::addr($cPlate), $edge->value, $a, $q, $r, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result5($out->w, $out->slope, $out->mr, $out->mt, $out->shear);
    }

    /** The deflection, slope, moments and shear of a solid round plate under a uniform pressure. (C function `rm_platesshells_circular_uniform_f32`) */
    public static function circularUniformF32(Plate $plate, Edge $edge, float $a, float $q, float $r): Result5
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate_f32');
        $out = $ffi->new('RmPlatesshellsResult5_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_circular_uniform_f32(FFI::addr($cPlate), $edge->value, $a, $q, $r, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result5($out->w, $out->slope, $out->mr, $out->mt, $out->shear);
    }

    /** Annular plate under uniform pressure. (C function `rm_platesshells_annular_uniform`) */
    public static function annularUniform(Plate $plate, Edge $edge, float $a, float $b, float $q, float $r): Result5
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate');
        $out = $ffi->new('RmPlatesshellsResult5');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_annular_uniform(FFI::addr($cPlate), $edge->value, $a, $b, $q, $r, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result5($out->w, $out->slope, $out->mr, $out->mt, $out->shear);
    }

    /** Annular plate under uniform pressure. (C function `rm_platesshells_annular_uniform_f32`) */
    public static function annularUniformF32(Plate $plate, Edge $edge, float $a, float $b, float $q, float $r): Result5
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate_f32');
        $out = $ffi->new('RmPlatesshellsResult5_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_annular_uniform_f32(FFI::addr($cPlate), $edge->value, $a, $b, $q, $r, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result5($out->w, $out->slope, $out->mr, $out->mt, $out->shear);
    }

    /** Annular plate under a total force along the inner edge. (C function `rm_platesshells_annular_inner_load`) */
    public static function annularInnerLoad(Plate $plate, Edge $edge, float $a, float $b, float $p, float $r): Result5
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate');
        $out = $ffi->new('RmPlatesshellsResult5');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_annular_inner_load(FFI::addr($cPlate), $edge->value, $a, $b, $p, $r, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result5($out->w, $out->slope, $out->mr, $out->mt, $out->shear);
    }

    /** Annular plate under a total force along the inner edge. (C function `rm_platesshells_annular_inner_load_f32`) */
    public static function annularInnerLoadF32(Plate $plate, Edge $edge, float $a, float $b, float $p, float $r): Result5
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate_f32');
        $out = $ffi->new('RmPlatesshellsResult5_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_annular_inner_load_f32(FFI::addr($cPlate), $edge->value, $a, $b, $p, $r, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result5($out->w, $out->slope, $out->mr, $out->mt, $out->shear);
    }

    /** Circular plate under a central point force. (C function `rm_platesshells_circular_point`) */
    public static function circularPoint(Plate $plate, Edge $edge, float $a, float $p, float $r): Result5
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate');
        $out = $ffi->new('RmPlatesshellsResult5');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_circular_point(FFI::addr($cPlate), $edge->value, $a, $p, $r, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result5($out->w, $out->slope, $out->mr, $out->mt, $out->shear);
    }

    /** Circular plate under a central point force. (C function `rm_platesshells_circular_point_f32`) */
    public static function circularPointF32(Plate $plate, Edge $edge, float $a, float $p, float $r): Result5
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate_f32');
        $out = $ffi->new('RmPlatesshellsResult5_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_circular_point_f32(FFI::addr($cPlate), $edge->value, $a, $p, $r, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result5($out->w, $out->slope, $out->mr, $out->mt, $out->shear);
    }

    /** Circular plate under pressure on a central disk. (C function `rm_platesshells_circular_patch`) */
    public static function circularPatch(Plate $plate, Edge $edge, float $a, float $q, float $c, float $r): Result5
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate');
        $out = $ffi->new('RmPlatesshellsResult5');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_circular_patch(FFI::addr($cPlate), $edge->value, $a, $q, $c, $r, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result5($out->w, $out->slope, $out->mr, $out->mt, $out->shear);
    }

    /** Circular plate under pressure on a central disk. (C function `rm_platesshells_circular_patch_f32`) */
    public static function circularPatchF32(Plate $plate, Edge $edge, float $a, float $q, float $c, float $r): Result5
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate_f32');
        $out = $ffi->new('RmPlatesshellsResult5_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_circular_patch_f32(FFI::addr($cPlate), $edge->value, $a, $q, $c, $r, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result5($out->w, $out->slope, $out->mr, $out->mt, $out->shear);
    }

    /** Cylinder edge bending; loads points to [m0, q0]. (C function `rm_platesshells_cylinder_edge`) */
    public static function cylinderEdge(Plate $plate, float $radius, array $loads, float $x): Result4
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate');
        $cLoads = Native::floats($ffi, 'double', $loads, 2, 'loads');
        $out = $ffi->new('RmPlatesshellsResult4');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_cylinder_edge(FFI::addr($cPlate), $radius, $cLoads, $x, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result4($out->w, $out->slope, $out->mx, $out->qx);
    }

    /** Cylinder edge bending; loads points to [m0, q0]. (C function `rm_platesshells_cylinder_edge_f32`) */
    public static function cylinderEdgeF32(Plate $plate, float $radius, array $loads, float $x): Result4
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate_f32');
        $cLoads = Native::floats($ffi, 'float', $loads, 2, 'loads');
        $out = $ffi->new('RmPlatesshellsResult4_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_cylinder_edge_f32(FFI::addr($cPlate), $radius, $cLoads, $x, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result4($out->w, $out->slope, $out->mx, $out->qx);
    }

    /** Spherical dome membrane forces under weight per shell area. (C function `rm_platesshells_spherical_dome_weight`) */
    public static function sphericalDomeWeight(float $g, float $radius, float $phi): Result2
    {
        $ffi = Native::ffi();
        $out = $ffi->new('RmPlatesshellsResult2');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_spherical_dome_weight($g, $radius, $phi, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result2($out->n_meridian, $out->n_hoop);
    }

    /** Spherical dome membrane forces under weight per shell area. (C function `rm_platesshells_spherical_dome_weight_f32`) */
    public static function sphericalDomeWeightF32(float $g, float $radius, float $phi): Result2
    {
        $ffi = Native::ffi();
        $out = $ffi->new('RmPlatesshellsResult2_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_spherical_dome_weight_f32($g, $radius, $phi, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result2($out->n_meridian, $out->n_hoop);
    }

    /** Spherical dome membrane forces under snow per horizontal area. (C function `rm_platesshells_spherical_dome_snow`) */
    public static function sphericalDomeSnow(float $s, float $radius, float $phi): Result2
    {
        $ffi = Native::ffi();
        $out = $ffi->new('RmPlatesshellsResult2');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_spherical_dome_snow($s, $radius, $phi, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result2($out->n_meridian, $out->n_hoop);
    }

    /** Spherical dome membrane forces under snow per horizontal area. (C function `rm_platesshells_spherical_dome_snow_f32`) */
    public static function sphericalDomeSnowF32(float $s, float $radius, float $phi): Result2
    {
        $ffi = Native::ffi();
        $out = $ffi->new('RmPlatesshellsResult2_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_spherical_dome_snow_f32($s, $radius, $phi, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result2($out->n_meridian, $out->n_hoop);
    }

    /** Conical roof membrane forces under weight per shell area. (C function `rm_platesshells_conical_roof_weight`) */
    public static function conicalRoofWeight(float $g, float $alpha, float $s): Result2
    {
        $ffi = Native::ffi();
        $out = $ffi->new('RmPlatesshellsResult2');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_conical_roof_weight($g, $alpha, $s, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result2($out->n_meridian, $out->n_hoop);
    }

    /** Conical roof membrane forces under weight per shell area. (C function `rm_platesshells_conical_roof_weight_f32`) */
    public static function conicalRoofWeightF32(float $g, float $alpha, float $s): Result2
    {
        $ffi = Native::ffi();
        $out = $ffi->new('RmPlatesshellsResult2_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_conical_roof_weight_f32($g, $alpha, $s, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result2($out->n_meridian, $out->n_hoop);
    }

    /** Rectangular plate, two opposite edges simply supported, uniform pressure (Levy series). (C function `rm_platesshells_levy_simply_supported`) */
    public static function levySimplySupported(Plate $plate, array $size, float $q, array $at, int $terms): ResultMoments
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate');
        $cSize = Native::floats($ffi, 'double', $size, 2, 'size');
        $cAt = Native::floats($ffi, 'double', $at, 2, 'at');
        $out = $ffi->new('RmPlatesshellsResultMoments');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_levy_simply_supported(FFI::addr($cPlate), $cSize, $q, $cAt, $terms, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ResultMoments($out->w, $out->mx, $out->my, $out->mxy);
    }

    /** Rectangular plate, two opposite edges simply supported, uniform pressure (Levy series). (C function `rm_platesshells_levy_simply_supported_f32`) */
    public static function levySimplySupportedF32(Plate $plate, array $size, float $q, array $at, int $terms): ResultMoments
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate_f32');
        $cSize = Native::floats($ffi, 'float', $size, 2, 'size');
        $cAt = Native::floats($ffi, 'float', $at, 2, 'at');
        $out = $ffi->new('RmPlatesshellsResultMoments_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_levy_simply_supported_f32(FFI::addr($cPlate), $cSize, $q, $cAt, $terms, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ResultMoments($out->w, $out->mx, $out->my, $out->mxy);
    }

    /** Rectangular plate, two opposite edges simply supported and two clamped, uniform pressure. (C function `rm_platesshells_levy_clamped`) */
    public static function levyClamped(Plate $plate, array $size, float $q, array $at, int $terms): ResultMoments
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate');
        $cSize = Native::floats($ffi, 'double', $size, 2, 'size');
        $cAt = Native::floats($ffi, 'double', $at, 2, 'at');
        $out = $ffi->new('RmPlatesshellsResultMoments');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_levy_clamped(FFI::addr($cPlate), $cSize, $q, $cAt, $terms, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ResultMoments($out->w, $out->mx, $out->my, $out->mxy);
    }

    /** Rectangular plate, two opposite edges simply supported and two clamped, uniform pressure. (C function `rm_platesshells_levy_clamped_f32`) */
    public static function levyClampedF32(Plate $plate, array $size, float $q, array $at, int $terms): ResultMoments
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate_f32');
        $cSize = Native::floats($ffi, 'float', $size, 2, 'size');
        $cAt = Native::floats($ffi, 'float', $at, 2, 'at');
        $out = $ffi->new('RmPlatesshellsResultMoments_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_levy_clamped_f32(FFI::addr($cPlate), $cSize, $q, $cAt, $terms, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ResultMoments($out->w, $out->mx, $out->my, $out->mxy);
    }

    /** Membrane forces of a sphere under pressure. (C function `rm_platesshells_sphere_pressure`) */
    public static function spherePressure(float $p, float $radius): Result2
    {
        $ffi = Native::ffi();
        $out = $ffi->new('RmPlatesshellsResult2');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_sphere_pressure($p, $radius, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result2($out->n_meridian, $out->n_hoop);
    }

    /** Membrane forces of a sphere under pressure. (C function `rm_platesshells_sphere_pressure_f32`) */
    public static function spherePressureF32(float $p, float $radius): Result2
    {
        $ffi = Native::ffi();
        $out = $ffi->new('RmPlatesshellsResult2_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_sphere_pressure_f32($p, $radius, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result2($out->n_meridian, $out->n_hoop);
    }

    /** Membrane forces of a cylinder under pressure. (C function `rm_platesshells_cylinder_pressure`) */
    public static function cylinderPressure(float $p, float $radius): Result2
    {
        $ffi = Native::ffi();
        $out = $ffi->new('RmPlatesshellsResult2');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_cylinder_pressure($p, $radius, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result2($out->n_meridian, $out->n_hoop);
    }

    /** Membrane forces of a cylinder under pressure. (C function `rm_platesshells_cylinder_pressure_f32`) */
    public static function cylinderPressureF32(float $p, float $radius): Result2
    {
        $ffi = Native::ffi();
        $out = $ffi->new('RmPlatesshellsResult2_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_cylinder_pressure_f32($p, $radius, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result2($out->n_meridian, $out->n_hoop);
    }

    /** Membrane forces of a cone under pressure. (C function `rm_platesshells_cone_pressure`) */
    public static function conePressure(float $p, float $alpha, float $r0): Result2
    {
        $ffi = Native::ffi();
        $out = $ffi->new('RmPlatesshellsResult2');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_cone_pressure($p, $alpha, $r0, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result2($out->n_meridian, $out->n_hoop);
    }

    /** Membrane forces of a cone under pressure. (C function `rm_platesshells_cone_pressure_f32`) */
    public static function conePressureF32(float $p, float $alpha, float $r0): Result2
    {
        $ffi = Native::ffi();
        $out = $ffi->new('RmPlatesshellsResult2_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_cone_pressure_f32($p, $alpha, $r0, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result2($out->n_meridian, $out->n_hoop);
    }

    /** Membrane forces of an ellipsoid of revolution under pressure. (C function `rm_platesshells_ellipsoid_pressure`) */
    public static function ellipsoidPressure(float $p, float $a, float $b, float $phi): Result2
    {
        $ffi = Native::ffi();
        $out = $ffi->new('RmPlatesshellsResult2');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_ellipsoid_pressure($p, $a, $b, $phi, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result2($out->n_meridian, $out->n_hoop);
    }

    /** Membrane forces of an ellipsoid of revolution under pressure. (C function `rm_platesshells_ellipsoid_pressure_f32`) */
    public static function ellipsoidPressureF32(float $p, float $a, float $b, float $phi): Result2
    {
        $ffi = Native::ffi();
        $out = $ffi->new('RmPlatesshellsResult2_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_ellipsoid_pressure_f32($p, $a, $b, $phi, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result2($out->n_meridian, $out->n_hoop);
    }

    /** Membrane forces of a torus under pressure. (C function `rm_platesshells_torus_pressure`) */
    public static function torusPressure(float $p, float $a, float $r0, float $phi): Result2
    {
        $ffi = Native::ffi();
        $out = $ffi->new('RmPlatesshellsResult2');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_torus_pressure($p, $a, $r0, $phi, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result2($out->n_meridian, $out->n_hoop);
    }

    /** Membrane forces of a torus under pressure. (C function `rm_platesshells_torus_pressure_f32`) */
    public static function torusPressureF32(float $p, float $a, float $r0, float $phi): Result2
    {
        $ffi = Native::ffi();
        $out = $ffi->new('RmPlatesshellsResult2_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_torus_pressure_f32($p, $a, $r0, $phi, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result2($out->n_meridian, $out->n_hoop);
    }

    /** Simply supported rectangular plate under uniform pressure (Navier series). (C function `rm_platesshells_navier_uniform`) */
    public static function navierUniform(Plate $plate, array $size, float $q, array $at, int $terms): ResultMoments
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate');
        $cSize = Native::floats($ffi, 'double', $size, 2, 'size');
        $cAt = Native::floats($ffi, 'double', $at, 2, 'at');
        $out = $ffi->new('RmPlatesshellsResultMoments');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_navier_uniform(FFI::addr($cPlate), $cSize, $q, $cAt, $terms, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ResultMoments($out->w, $out->mx, $out->my, $out->mxy);
    }

    /** Simply supported rectangular plate under uniform pressure (Navier series). (C function `rm_platesshells_navier_uniform_f32`) */
    public static function navierUniformF32(Plate $plate, array $size, float $q, array $at, int $terms): ResultMoments
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate_f32');
        $cSize = Native::floats($ffi, 'float', $size, 2, 'size');
        $cAt = Native::floats($ffi, 'float', $at, 2, 'at');
        $out = $ffi->new('RmPlatesshellsResultMoments_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_navier_uniform_f32(FFI::addr($cPlate), $cSize, $q, $cAt, $terms, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ResultMoments($out->w, $out->mx, $out->my, $out->mxy);
    }

    /** Simply supported rectangular plate under pressure on a patch [xi, eta, u, v]. (C function `rm_platesshells_navier_patch`) */
    public static function navierPatch(Plate $plate, array $size, float $q, array $patch, array $at, int $terms): ResultMoments
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate');
        $cSize = Native::floats($ffi, 'double', $size, 2, 'size');
        $cPatch = Native::floats($ffi, 'double', $patch, 4, 'patch');
        $cAt = Native::floats($ffi, 'double', $at, 2, 'at');
        $out = $ffi->new('RmPlatesshellsResultMoments');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_navier_patch(FFI::addr($cPlate), $cSize, $q, $cPatch, $cAt, $terms, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ResultMoments($out->w, $out->mx, $out->my, $out->mxy);
    }

    /** Simply supported rectangular plate under pressure on a patch [xi, eta, u, v]. (C function `rm_platesshells_navier_patch_f32`) */
    public static function navierPatchF32(Plate $plate, array $size, float $q, array $patch, array $at, int $terms): ResultMoments
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate_f32');
        $cSize = Native::floats($ffi, 'float', $size, 2, 'size');
        $cPatch = Native::floats($ffi, 'float', $patch, 4, 'patch');
        $cAt = Native::floats($ffi, 'float', $at, 2, 'at');
        $out = $ffi->new('RmPlatesshellsResultMoments_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_navier_patch_f32(FFI::addr($cPlate), $cSize, $q, $cPatch, $cAt, $terms, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ResultMoments($out->w, $out->mx, $out->my, $out->mxy);
    }

    /** Simply supported rectangular plate under a point force at load. (C function `rm_platesshells_navier_point`) */
    public static function navierPoint(Plate $plate, array $size, float $p, array $load, array $at, int $terms): ResultMoments
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate');
        $cSize = Native::floats($ffi, 'double', $size, 2, 'size');
        $cLoad = Native::floats($ffi, 'double', $load, 2, 'load');
        $cAt = Native::floats($ffi, 'double', $at, 2, 'at');
        $out = $ffi->new('RmPlatesshellsResultMoments');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_navier_point(FFI::addr($cPlate), $cSize, $p, $cLoad, $cAt, $terms, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ResultMoments($out->w, $out->mx, $out->my, $out->mxy);
    }

    /** Simply supported rectangular plate under a point force at load. (C function `rm_platesshells_navier_point_f32`) */
    public static function navierPointF32(Plate $plate, array $size, float $p, array $load, array $at, int $terms): ResultMoments
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate_f32');
        $cSize = Native::floats($ffi, 'float', $size, 2, 'size');
        $cLoad = Native::floats($ffi, 'float', $load, 2, 'load');
        $cAt = Native::floats($ffi, 'float', $at, 2, 'at');
        $out = $ffi->new('RmPlatesshellsResultMoments_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_navier_point_f32(FFI::addr($cPlate), $cSize, $p, $cLoad, $cAt, $terms, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ResultMoments($out->w, $out->mx, $out->my, $out->mxy);
    }

    /** `annular_uniform_edges`: edges points to two codes; inner/outer: 0 supported, 1 clamped, 2 guided, 3 free. (C function `rm_platesshells_annular_uniform_edges`) */
    public static function annularUniformEdges(Plate $plate, array $edges, float $a, float $b, float $q, float $r): Result5
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate');
        $cEdges = Native::edges($ffi, $edges, AnnularEdge::class);
        $out = $ffi->new('RmPlatesshellsResult5');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_annular_uniform_edges(FFI::addr($cPlate), $cEdges, $a, $b, $q, $r, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result5($out->w, $out->slope, $out->mr, $out->mt, $out->shear);
    }

    /** `annular_uniform_edges`: edges points to two codes; inner/outer: 0 supported, 1 clamped, 2 guided, 3 free. (C function `rm_platesshells_annular_uniform_edges_f32`) */
    public static function annularUniformEdgesF32(Plate $plate, array $edges, float $a, float $b, float $q, float $r): Result5
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate_f32');
        $cEdges = Native::edges($ffi, $edges, AnnularEdge::class);
        $out = $ffi->new('RmPlatesshellsResult5_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_annular_uniform_edges_f32(FFI::addr($cPlate), $cEdges, $a, $b, $q, $r, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result5($out->w, $out->slope, $out->mr, $out->mt, $out->shear);
    }

    /** `annular_ring`: edges points to two codes; inner/outer: 0 supported, 1 clamped, 2 guided, 3 free. (C function `rm_platesshells_annular_ring`) */
    public static function annularRing(Plate $plate, array $edges, float $a, float $b, float $p, float $c, float $r): Result5
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate');
        $cEdges = Native::edges($ffi, $edges, AnnularEdge::class);
        $out = $ffi->new('RmPlatesshellsResult5');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_annular_ring(FFI::addr($cPlate), $cEdges, $a, $b, $p, $c, $r, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result5($out->w, $out->slope, $out->mr, $out->mt, $out->shear);
    }

    /** `annular_ring`: edges points to two codes; inner/outer: 0 supported, 1 clamped, 2 guided, 3 free. (C function `rm_platesshells_annular_ring_f32`) */
    public static function annularRingF32(Plate $plate, array $edges, float $a, float $b, float $p, float $c, float $r): Result5
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate_f32');
        $cEdges = Native::edges($ffi, $edges, AnnularEdge::class);
        $out = $ffi->new('RmPlatesshellsResult5_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_annular_ring_f32(FFI::addr($cPlate), $cEdges, $a, $b, $p, $c, $r, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Result5($out->w, $out->slope, $out->mr, $out->mt, $out->shear);
    }

    /** `levy_edges_uniform`: edges points to two codes; lower/upper: 0 supported, 1 clamped, 2 free. (C function `rm_platesshells_levy_edges_uniform`) */
    public static function levyEdgesUniform(Plate $plate, array $edges, array $size, float $q, array $at, int $terms): ResultMoments
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate');
        $cEdges = Native::edges($ffi, $edges, LevyEdge::class);
        $cSize = Native::floats($ffi, 'double', $size, 2, 'size');
        $cAt = Native::floats($ffi, 'double', $at, 2, 'at');
        $out = $ffi->new('RmPlatesshellsResultMoments');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_levy_edges_uniform(FFI::addr($cPlate), $cEdges, $cSize, $q, $cAt, $terms, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ResultMoments($out->w, $out->mx, $out->my, $out->mxy);
    }

    /** `levy_edges_uniform`: edges points to two codes; lower/upper: 0 supported, 1 clamped, 2 free. (C function `rm_platesshells_levy_edges_uniform_f32`) */
    public static function levyEdgesUniformF32(Plate $plate, array $edges, array $size, float $q, array $at, int $terms): ResultMoments
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate_f32');
        $cEdges = Native::edges($ffi, $edges, LevyEdge::class);
        $cSize = Native::floats($ffi, 'float', $size, 2, 'size');
        $cAt = Native::floats($ffi, 'float', $at, 2, 'at');
        $out = $ffi->new('RmPlatesshellsResultMoments_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_levy_edges_uniform_f32(FFI::addr($cPlate), $cEdges, $cSize, $q, $cAt, $terms, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ResultMoments($out->w, $out->mx, $out->my, $out->mxy);
    }

    /** `levy_edges_hydrostatic`: edges points to two codes; lower/upper: 0 supported, 1 clamped, 2 free. (C function `rm_platesshells_levy_edges_hydrostatic`) */
    public static function levyEdgesHydrostatic(Plate $plate, array $edges, array $size, array $q, array $at, int $terms): ResultMoments
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate');
        $cEdges = Native::edges($ffi, $edges, LevyEdge::class);
        $cSize = Native::floats($ffi, 'double', $size, 2, 'size');
        $cQ = Native::floats($ffi, 'double', $q, 2, 'q');
        $cAt = Native::floats($ffi, 'double', $at, 2, 'at');
        $out = $ffi->new('RmPlatesshellsResultMoments');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_levy_edges_hydrostatic(FFI::addr($cPlate), $cEdges, $cSize, $cQ, $cAt, $terms, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ResultMoments($out->w, $out->mx, $out->my, $out->mxy);
    }

    /** `levy_edges_hydrostatic`: edges points to two codes; lower/upper: 0 supported, 1 clamped, 2 free. (C function `rm_platesshells_levy_edges_hydrostatic_f32`) */
    public static function levyEdgesHydrostaticF32(Plate $plate, array $edges, array $size, array $q, array $at, int $terms): ResultMoments
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate_f32');
        $cEdges = Native::edges($ffi, $edges, LevyEdge::class);
        $cSize = Native::floats($ffi, 'float', $size, 2, 'size');
        $cQ = Native::floats($ffi, 'float', $q, 2, 'q');
        $cAt = Native::floats($ffi, 'float', $at, 2, 'at');
        $out = $ffi->new('RmPlatesshellsResultMoments_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_levy_edges_hydrostatic_f32(FFI::addr($cPlate), $cEdges, $cSize, $cQ, $cAt, $terms, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ResultMoments($out->w, $out->mx, $out->my, $out->mxy);
    }

    /** `levy_edges_point`: edges points to two codes; lower/upper: 0 supported, 1 clamped, 2 free. (C function `rm_platesshells_levy_edges_point`) */
    public static function levyEdgesPoint(Plate $plate, array $edges, array $size, float $p, array $loadAt, array $at, int $terms): ResultMoments
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate');
        $cEdges = Native::edges($ffi, $edges, LevyEdge::class);
        $cSize = Native::floats($ffi, 'double', $size, 2, 'size');
        $cLoadAt = Native::floats($ffi, 'double', $loadAt, 2, 'load_at');
        $cAt = Native::floats($ffi, 'double', $at, 2, 'at');
        $out = $ffi->new('RmPlatesshellsResultMoments');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_levy_edges_point(FFI::addr($cPlate), $cEdges, $cSize, $p, $cLoadAt, $cAt, $terms, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ResultMoments($out->w, $out->mx, $out->my, $out->mxy);
    }

    /** `levy_edges_point`: edges points to two codes; lower/upper: 0 supported, 1 clamped, 2 free. (C function `rm_platesshells_levy_edges_point_f32`) */
    public static function levyEdgesPointF32(Plate $plate, array $edges, array $size, float $p, array $loadAt, array $at, int $terms): ResultMoments
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate_f32');
        $cEdges = Native::edges($ffi, $edges, LevyEdge::class);
        $cSize = Native::floats($ffi, 'float', $size, 2, 'size');
        $cLoadAt = Native::floats($ffi, 'float', $loadAt, 2, 'load_at');
        $cAt = Native::floats($ffi, 'float', $at, 2, 'at');
        $out = $ffi->new('RmPlatesshellsResultMoments_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_levy_edges_point_f32(FFI::addr($cPlate), $cEdges, $cSize, $p, $cLoadAt, $cAt, $terms, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ResultMoments($out->w, $out->mx, $out->my, $out->mxy);
    }

    /** Circular plate under one off-centre force; at is [r, theta]; returns w, mr, mt, mrt. (C function `rm_platesshells_circular_offcentre`) */
    public static function circularOffcentre(Plate $plate, Edge $edge, float $a, float $p, float $c, array $at, int $terms): ResultOffcentre
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate');
        $cAt = Native::floats($ffi, 'double', $at, 2, 'at');
        $out = $ffi->new('RmPlatesshellsResultOffcentre');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_circular_offcentre(FFI::addr($cPlate), $edge->value, $a, $p, $c, $cAt, $terms, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ResultOffcentre($out->w, $out->mr, $out->mt, $out->mrt);
    }

    /** Circular plate under one off-centre force; at is [r, theta]; returns w, mr, mt, mrt. (C function `rm_platesshells_circular_offcentre_f32`) */
    public static function circularOffcentreF32(Plate $plate, Edge $edge, float $a, float $p, float $c, array $at, int $terms): ResultOffcentre
    {
        $ffi = Native::ffi();
        $cPlate = Native::plate($ffi, $plate, 'RmPlatesshellsPlate_f32');
        $cAt = Native::floats($ffi, 'float', $at, 2, 'at');
        $out = $ffi->new('RmPlatesshellsResultOffcentre_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_circular_offcentre_f32(FFI::addr($cPlate), $edge->value, $a, $p, $c, $cAt, $terms, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new ResultOffcentre($out->w, $out->mr, $out->mt, $out->mrt);
    }

    /** The kind of a code: `code & 255`. (C function `rm_platesshells_error_kind`) */
    public static function errorKind(int $code): int
    {
        $ffi = Native::ffi();
        return $ffi->rm_platesshells_error_kind($code);
    }

    /** The name of a kind as a static 0 terminated text; `unknown` for another value. (C function `rm_platesshells_error_kind_name`) */
    public static function errorKindName(int $code): string
    {
        $ffi = Native::ffi();
        return FFI::string($ffi->rm_platesshells_error_kind_name($code));
    }

    /** The version of the library as a static 0 terminated text. (C function `rm_platesshells_version`) */
    public static function version(): string
    {
        $ffi = Native::ffi();
        return FFI::string($ffi->rm_platesshells_version());
    }

    /** Method ST: sums terms until a term is at most `rel_tol` times the partial sum. Writes the sum and the number of terms used. Not a divergence test. (C function `rm_platesshells_series_sum_st`) */
    public static function seriesSumSt(callable $term, int $maxTerms, float $relTol): SeriesResult
    {
        $ffi = Native::ffi();
        $failure = null;
        $callback = static function (int $k, mixed $context) use ($term, &$failure): float {
            if ($failure !== null) {
                return NAN;
            }
            try {
                return (float) $term($k);
            } catch (\Throwable $error) {
                $failure = $error;
                return NAN;
            }
        };
        $sum = $ffi->new('double');
        $used = $ffi->new('uint32_t');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_series_sum_st($callback, null, $maxTerms, $relTol, FFI::addr($sum), FFI::addr($used), FFI::addr($detail));
        if ($failure !== null) {
            throw $failure;
        }
        Native::check($code, $detail);
        return new SeriesResult($sum->cdata, $used->cdata);
    }

    /** Method A2: Aitken delta-squared on the partial sums; stops when two successive estimates agree to `rel_tol`. Needs `max_terms >= 3`. Writes the sum and the number of terms used. (C function `rm_platesshells_series_sum_aitken`) */
    public static function seriesSumAitken(callable $term, int $maxTerms, float $relTol): SeriesResult
    {
        $ffi = Native::ffi();
        $failure = null;
        $callback = static function (int $k, mixed $context) use ($term, &$failure): float {
            if ($failure !== null) {
                return NAN;
            }
            try {
                return (float) $term($k);
            } catch (\Throwable $error) {
                $failure = $error;
                return NAN;
            }
        };
        $sum = $ffi->new('double');
        $used = $ffi->new('uint32_t');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_series_sum_aitken($callback, null, $maxTerms, $relTol, FFI::addr($sum), FFI::addr($used), FFI::addr($detail));
        if ($failure !== null) {
            throw $failure;
        }
        Native::check($code, $detail);
        return new SeriesResult($sum->cdata, $used->cdata);
    }

    /** Uncertain `circular_uniform`: measured plate and inputs. (C function `rm_platesshells_circular_uniform_u`) */
    public static function circularUniformMeasured(MeasuredPlate $plate, Edge $edge, Measured $a, Measured $q, Measured $r): Uncertain5
    {
        $ffi = Native::ffi();
        $cPlate = Native::mplate($ffi, $plate, 'RmPlatesshellsMeasuredPlate');
        $cA = Native::measured($ffi, $a, 'rm_measured');
        $cQ = Native::measured($ffi, $q, 'rm_measured');
        $cR = Native::measured($ffi, $r, 'rm_measured');
        $out = $ffi->new('RmPlatesshellsUncertain5');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_circular_uniform_u(FFI::addr($cPlate), $edge->value, $cA, $cQ, $cR, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain5(new Output($out->w->value, $out->w->std_dev, $out->w->note), new Output($out->slope->value, $out->slope->std_dev, $out->slope->note), new Output($out->mr->value, $out->mr->std_dev, $out->mr->note), new Output($out->mt->value, $out->mt->std_dev, $out->mt->note), new Output($out->shear->value, $out->shear->std_dev, $out->shear->note));
    }

    /** Uncertain `circular_uniform`: measured plate and inputs. (C function `rm_platesshells_circular_uniform_f32_u`) */
    public static function circularUniformF32Measured(MeasuredPlate $plate, Edge $edge, Measured $a, Measured $q, Measured $r): Uncertain5
    {
        $ffi = Native::ffi();
        $cPlate = Native::mplate($ffi, $plate, 'RmPlatesshellsMeasuredPlate_f32');
        $cA = Native::measured($ffi, $a, 'rm_measured_f32');
        $cQ = Native::measured($ffi, $q, 'rm_measured_f32');
        $cR = Native::measured($ffi, $r, 'rm_measured_f32');
        $out = $ffi->new('RmPlatesshellsUncertain5_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_circular_uniform_f32_u(FFI::addr($cPlate), $edge->value, $cA, $cQ, $cR, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain5(new Output($out->w->value, $out->w->std_dev, $out->w->note), new Output($out->slope->value, $out->slope->std_dev, $out->slope->note), new Output($out->mr->value, $out->mr->std_dev, $out->mr->note), new Output($out->mt->value, $out->mt->std_dev, $out->mt->note), new Output($out->shear->value, $out->shear->std_dev, $out->shear->note));
    }

    /** Uncertain `annular_uniform`. (C function `rm_platesshells_annular_uniform_u`) */
    public static function annularUniformMeasured(MeasuredPlate $plate, Edge $edge, Measured $a, Measured $b, Measured $q, Measured $r): Uncertain5
    {
        $ffi = Native::ffi();
        $cPlate = Native::mplate($ffi, $plate, 'RmPlatesshellsMeasuredPlate');
        $cA = Native::measured($ffi, $a, 'rm_measured');
        $cB = Native::measured($ffi, $b, 'rm_measured');
        $cQ = Native::measured($ffi, $q, 'rm_measured');
        $cR = Native::measured($ffi, $r, 'rm_measured');
        $out = $ffi->new('RmPlatesshellsUncertain5');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_annular_uniform_u(FFI::addr($cPlate), $edge->value, $cA, $cB, $cQ, $cR, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain5(new Output($out->w->value, $out->w->std_dev, $out->w->note), new Output($out->slope->value, $out->slope->std_dev, $out->slope->note), new Output($out->mr->value, $out->mr->std_dev, $out->mr->note), new Output($out->mt->value, $out->mt->std_dev, $out->mt->note), new Output($out->shear->value, $out->shear->std_dev, $out->shear->note));
    }

    /** Uncertain `annular_uniform`. (C function `rm_platesshells_annular_uniform_f32_u`) */
    public static function annularUniformF32Measured(MeasuredPlate $plate, Edge $edge, Measured $a, Measured $b, Measured $q, Measured $r): Uncertain5
    {
        $ffi = Native::ffi();
        $cPlate = Native::mplate($ffi, $plate, 'RmPlatesshellsMeasuredPlate_f32');
        $cA = Native::measured($ffi, $a, 'rm_measured_f32');
        $cB = Native::measured($ffi, $b, 'rm_measured_f32');
        $cQ = Native::measured($ffi, $q, 'rm_measured_f32');
        $cR = Native::measured($ffi, $r, 'rm_measured_f32');
        $out = $ffi->new('RmPlatesshellsUncertain5_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_annular_uniform_f32_u(FFI::addr($cPlate), $edge->value, $cA, $cB, $cQ, $cR, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain5(new Output($out->w->value, $out->w->std_dev, $out->w->note), new Output($out->slope->value, $out->slope->std_dev, $out->slope->note), new Output($out->mr->value, $out->mr->std_dev, $out->mr->note), new Output($out->mt->value, $out->mt->std_dev, $out->mt->note), new Output($out->shear->value, $out->shear->std_dev, $out->shear->note));
    }

    /** Uncertain `annular_inner_load`. (C function `rm_platesshells_annular_inner_load_u`) */
    public static function annularInnerLoadMeasured(MeasuredPlate $plate, Edge $edge, Measured $a, Measured $b, Measured $p, Measured $r): Uncertain5
    {
        $ffi = Native::ffi();
        $cPlate = Native::mplate($ffi, $plate, 'RmPlatesshellsMeasuredPlate');
        $cA = Native::measured($ffi, $a, 'rm_measured');
        $cB = Native::measured($ffi, $b, 'rm_measured');
        $cP = Native::measured($ffi, $p, 'rm_measured');
        $cR = Native::measured($ffi, $r, 'rm_measured');
        $out = $ffi->new('RmPlatesshellsUncertain5');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_annular_inner_load_u(FFI::addr($cPlate), $edge->value, $cA, $cB, $cP, $cR, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain5(new Output($out->w->value, $out->w->std_dev, $out->w->note), new Output($out->slope->value, $out->slope->std_dev, $out->slope->note), new Output($out->mr->value, $out->mr->std_dev, $out->mr->note), new Output($out->mt->value, $out->mt->std_dev, $out->mt->note), new Output($out->shear->value, $out->shear->std_dev, $out->shear->note));
    }

    /** Uncertain `annular_inner_load`. (C function `rm_platesshells_annular_inner_load_f32_u`) */
    public static function annularInnerLoadF32Measured(MeasuredPlate $plate, Edge $edge, Measured $a, Measured $b, Measured $p, Measured $r): Uncertain5
    {
        $ffi = Native::ffi();
        $cPlate = Native::mplate($ffi, $plate, 'RmPlatesshellsMeasuredPlate_f32');
        $cA = Native::measured($ffi, $a, 'rm_measured_f32');
        $cB = Native::measured($ffi, $b, 'rm_measured_f32');
        $cP = Native::measured($ffi, $p, 'rm_measured_f32');
        $cR = Native::measured($ffi, $r, 'rm_measured_f32');
        $out = $ffi->new('RmPlatesshellsUncertain5_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_annular_inner_load_f32_u(FFI::addr($cPlate), $edge->value, $cA, $cB, $cP, $cR, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain5(new Output($out->w->value, $out->w->std_dev, $out->w->note), new Output($out->slope->value, $out->slope->std_dev, $out->slope->note), new Output($out->mr->value, $out->mr->std_dev, $out->mr->note), new Output($out->mt->value, $out->mt->std_dev, $out->mt->note), new Output($out->shear->value, $out->shear->std_dev, $out->shear->note));
    }

    /** Uncertain `circular_point`. (C function `rm_platesshells_circular_point_u`) */
    public static function circularPointMeasured(MeasuredPlate $plate, Edge $edge, Measured $a, Measured $p, Measured $r): Uncertain5
    {
        $ffi = Native::ffi();
        $cPlate = Native::mplate($ffi, $plate, 'RmPlatesshellsMeasuredPlate');
        $cA = Native::measured($ffi, $a, 'rm_measured');
        $cP = Native::measured($ffi, $p, 'rm_measured');
        $cR = Native::measured($ffi, $r, 'rm_measured');
        $out = $ffi->new('RmPlatesshellsUncertain5');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_circular_point_u(FFI::addr($cPlate), $edge->value, $cA, $cP, $cR, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain5(new Output($out->w->value, $out->w->std_dev, $out->w->note), new Output($out->slope->value, $out->slope->std_dev, $out->slope->note), new Output($out->mr->value, $out->mr->std_dev, $out->mr->note), new Output($out->mt->value, $out->mt->std_dev, $out->mt->note), new Output($out->shear->value, $out->shear->std_dev, $out->shear->note));
    }

    /** Uncertain `circular_point`. (C function `rm_platesshells_circular_point_f32_u`) */
    public static function circularPointF32Measured(MeasuredPlate $plate, Edge $edge, Measured $a, Measured $p, Measured $r): Uncertain5
    {
        $ffi = Native::ffi();
        $cPlate = Native::mplate($ffi, $plate, 'RmPlatesshellsMeasuredPlate_f32');
        $cA = Native::measured($ffi, $a, 'rm_measured_f32');
        $cP = Native::measured($ffi, $p, 'rm_measured_f32');
        $cR = Native::measured($ffi, $r, 'rm_measured_f32');
        $out = $ffi->new('RmPlatesshellsUncertain5_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_circular_point_f32_u(FFI::addr($cPlate), $edge->value, $cA, $cP, $cR, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain5(new Output($out->w->value, $out->w->std_dev, $out->w->note), new Output($out->slope->value, $out->slope->std_dev, $out->slope->note), new Output($out->mr->value, $out->mr->std_dev, $out->mr->note), new Output($out->mt->value, $out->mt->std_dev, $out->mt->note), new Output($out->shear->value, $out->shear->std_dev, $out->shear->note));
    }

    /** Uncertain `circular_patch`. (C function `rm_platesshells_circular_patch_u`) */
    public static function circularPatchMeasured(MeasuredPlate $plate, Edge $edge, Measured $a, Measured $q, Measured $c, Measured $r): Uncertain5
    {
        $ffi = Native::ffi();
        $cPlate = Native::mplate($ffi, $plate, 'RmPlatesshellsMeasuredPlate');
        $cA = Native::measured($ffi, $a, 'rm_measured');
        $cQ = Native::measured($ffi, $q, 'rm_measured');
        $cC = Native::measured($ffi, $c, 'rm_measured');
        $cR = Native::measured($ffi, $r, 'rm_measured');
        $out = $ffi->new('RmPlatesshellsUncertain5');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_circular_patch_u(FFI::addr($cPlate), $edge->value, $cA, $cQ, $cC, $cR, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain5(new Output($out->w->value, $out->w->std_dev, $out->w->note), new Output($out->slope->value, $out->slope->std_dev, $out->slope->note), new Output($out->mr->value, $out->mr->std_dev, $out->mr->note), new Output($out->mt->value, $out->mt->std_dev, $out->mt->note), new Output($out->shear->value, $out->shear->std_dev, $out->shear->note));
    }

    /** Uncertain `circular_patch`. (C function `rm_platesshells_circular_patch_f32_u`) */
    public static function circularPatchF32Measured(MeasuredPlate $plate, Edge $edge, Measured $a, Measured $q, Measured $c, Measured $r): Uncertain5
    {
        $ffi = Native::ffi();
        $cPlate = Native::mplate($ffi, $plate, 'RmPlatesshellsMeasuredPlate_f32');
        $cA = Native::measured($ffi, $a, 'rm_measured_f32');
        $cQ = Native::measured($ffi, $q, 'rm_measured_f32');
        $cC = Native::measured($ffi, $c, 'rm_measured_f32');
        $cR = Native::measured($ffi, $r, 'rm_measured_f32');
        $out = $ffi->new('RmPlatesshellsUncertain5_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_circular_patch_f32_u(FFI::addr($cPlate), $edge->value, $cA, $cQ, $cC, $cR, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain5(new Output($out->w->value, $out->w->std_dev, $out->w->note), new Output($out->slope->value, $out->slope->std_dev, $out->slope->note), new Output($out->mr->value, $out->mr->std_dev, $out->mr->note), new Output($out->mt->value, $out->mt->std_dev, $out->mt->note), new Output($out->shear->value, $out->shear->std_dev, $out->shear->note));
    }

    /** Uncertain `spherical_dome_weight`. (C function `rm_platesshells_spherical_dome_weight_u`) */
    public static function sphericalDomeWeightMeasured(Measured $g, Measured $radius, Measured $phi): Uncertain2
    {
        $ffi = Native::ffi();
        $cG = Native::measured($ffi, $g, 'rm_measured');
        $cRadius = Native::measured($ffi, $radius, 'rm_measured');
        $cPhi = Native::measured($ffi, $phi, 'rm_measured');
        $out = $ffi->new('RmPlatesshellsUncertain2');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_spherical_dome_weight_u($cG, $cRadius, $cPhi, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain2(new Output($out->n_meridian->value, $out->n_meridian->std_dev, $out->n_meridian->note), new Output($out->n_hoop->value, $out->n_hoop->std_dev, $out->n_hoop->note));
    }

    /** Uncertain `spherical_dome_weight`. (C function `rm_platesshells_spherical_dome_weight_f32_u`) */
    public static function sphericalDomeWeightF32Measured(Measured $g, Measured $radius, Measured $phi): Uncertain2
    {
        $ffi = Native::ffi();
        $cG = Native::measured($ffi, $g, 'rm_measured_f32');
        $cRadius = Native::measured($ffi, $radius, 'rm_measured_f32');
        $cPhi = Native::measured($ffi, $phi, 'rm_measured_f32');
        $out = $ffi->new('RmPlatesshellsUncertain2_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_spherical_dome_weight_f32_u($cG, $cRadius, $cPhi, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain2(new Output($out->n_meridian->value, $out->n_meridian->std_dev, $out->n_meridian->note), new Output($out->n_hoop->value, $out->n_hoop->std_dev, $out->n_hoop->note));
    }

    /** Uncertain `spherical_dome_snow`. (C function `rm_platesshells_spherical_dome_snow_u`) */
    public static function sphericalDomeSnowMeasured(Measured $s, Measured $radius, Measured $phi): Uncertain2
    {
        $ffi = Native::ffi();
        $cS = Native::measured($ffi, $s, 'rm_measured');
        $cRadius = Native::measured($ffi, $radius, 'rm_measured');
        $cPhi = Native::measured($ffi, $phi, 'rm_measured');
        $out = $ffi->new('RmPlatesshellsUncertain2');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_spherical_dome_snow_u($cS, $cRadius, $cPhi, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain2(new Output($out->n_meridian->value, $out->n_meridian->std_dev, $out->n_meridian->note), new Output($out->n_hoop->value, $out->n_hoop->std_dev, $out->n_hoop->note));
    }

    /** Uncertain `spherical_dome_snow`. (C function `rm_platesshells_spherical_dome_snow_f32_u`) */
    public static function sphericalDomeSnowF32Measured(Measured $s, Measured $radius, Measured $phi): Uncertain2
    {
        $ffi = Native::ffi();
        $cS = Native::measured($ffi, $s, 'rm_measured_f32');
        $cRadius = Native::measured($ffi, $radius, 'rm_measured_f32');
        $cPhi = Native::measured($ffi, $phi, 'rm_measured_f32');
        $out = $ffi->new('RmPlatesshellsUncertain2_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_spherical_dome_snow_f32_u($cS, $cRadius, $cPhi, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain2(new Output($out->n_meridian->value, $out->n_meridian->std_dev, $out->n_meridian->note), new Output($out->n_hoop->value, $out->n_hoop->std_dev, $out->n_hoop->note));
    }

    /** Uncertain `conical_roof_weight`. (C function `rm_platesshells_conical_roof_weight_u`) */
    public static function conicalRoofWeightMeasured(Measured $g, Measured $alpha, Measured $s): Uncertain2
    {
        $ffi = Native::ffi();
        $cG = Native::measured($ffi, $g, 'rm_measured');
        $cAlpha = Native::measured($ffi, $alpha, 'rm_measured');
        $cS = Native::measured($ffi, $s, 'rm_measured');
        $out = $ffi->new('RmPlatesshellsUncertain2');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_conical_roof_weight_u($cG, $cAlpha, $cS, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain2(new Output($out->n_meridian->value, $out->n_meridian->std_dev, $out->n_meridian->note), new Output($out->n_hoop->value, $out->n_hoop->std_dev, $out->n_hoop->note));
    }

    /** Uncertain `conical_roof_weight`. (C function `rm_platesshells_conical_roof_weight_f32_u`) */
    public static function conicalRoofWeightF32Measured(Measured $g, Measured $alpha, Measured $s): Uncertain2
    {
        $ffi = Native::ffi();
        $cG = Native::measured($ffi, $g, 'rm_measured_f32');
        $cAlpha = Native::measured($ffi, $alpha, 'rm_measured_f32');
        $cS = Native::measured($ffi, $s, 'rm_measured_f32');
        $out = $ffi->new('RmPlatesshellsUncertain2_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_conical_roof_weight_f32_u($cG, $cAlpha, $cS, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain2(new Output($out->n_meridian->value, $out->n_meridian->std_dev, $out->n_meridian->note), new Output($out->n_hoop->value, $out->n_hoop->std_dev, $out->n_hoop->note));
    }

    /** Uncertain `sphere_pressure`. (C function `rm_platesshells_sphere_pressure_u`) */
    public static function spherePressureMeasured(Measured $p, Measured $radius): Uncertain2
    {
        $ffi = Native::ffi();
        $cP = Native::measured($ffi, $p, 'rm_measured');
        $cRadius = Native::measured($ffi, $radius, 'rm_measured');
        $out = $ffi->new('RmPlatesshellsUncertain2');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_sphere_pressure_u($cP, $cRadius, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain2(new Output($out->n_meridian->value, $out->n_meridian->std_dev, $out->n_meridian->note), new Output($out->n_hoop->value, $out->n_hoop->std_dev, $out->n_hoop->note));
    }

    /** Uncertain `sphere_pressure`. (C function `rm_platesshells_sphere_pressure_f32_u`) */
    public static function spherePressureF32Measured(Measured $p, Measured $radius): Uncertain2
    {
        $ffi = Native::ffi();
        $cP = Native::measured($ffi, $p, 'rm_measured_f32');
        $cRadius = Native::measured($ffi, $radius, 'rm_measured_f32');
        $out = $ffi->new('RmPlatesshellsUncertain2_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_sphere_pressure_f32_u($cP, $cRadius, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain2(new Output($out->n_meridian->value, $out->n_meridian->std_dev, $out->n_meridian->note), new Output($out->n_hoop->value, $out->n_hoop->std_dev, $out->n_hoop->note));
    }

    /** Uncertain `cylinder_pressure`. (C function `rm_platesshells_cylinder_pressure_u`) */
    public static function cylinderPressureMeasured(Measured $p, Measured $radius): Uncertain2
    {
        $ffi = Native::ffi();
        $cP = Native::measured($ffi, $p, 'rm_measured');
        $cRadius = Native::measured($ffi, $radius, 'rm_measured');
        $out = $ffi->new('RmPlatesshellsUncertain2');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_cylinder_pressure_u($cP, $cRadius, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain2(new Output($out->n_meridian->value, $out->n_meridian->std_dev, $out->n_meridian->note), new Output($out->n_hoop->value, $out->n_hoop->std_dev, $out->n_hoop->note));
    }

    /** Uncertain `cylinder_pressure`. (C function `rm_platesshells_cylinder_pressure_f32_u`) */
    public static function cylinderPressureF32Measured(Measured $p, Measured $radius): Uncertain2
    {
        $ffi = Native::ffi();
        $cP = Native::measured($ffi, $p, 'rm_measured_f32');
        $cRadius = Native::measured($ffi, $radius, 'rm_measured_f32');
        $out = $ffi->new('RmPlatesshellsUncertain2_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_cylinder_pressure_f32_u($cP, $cRadius, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain2(new Output($out->n_meridian->value, $out->n_meridian->std_dev, $out->n_meridian->note), new Output($out->n_hoop->value, $out->n_hoop->std_dev, $out->n_hoop->note));
    }

    /** Uncertain `cone_pressure`. (C function `rm_platesshells_cone_pressure_u`) */
    public static function conePressureMeasured(Measured $p, Measured $alpha, Measured $r0): Uncertain2
    {
        $ffi = Native::ffi();
        $cP = Native::measured($ffi, $p, 'rm_measured');
        $cAlpha = Native::measured($ffi, $alpha, 'rm_measured');
        $cR0 = Native::measured($ffi, $r0, 'rm_measured');
        $out = $ffi->new('RmPlatesshellsUncertain2');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_cone_pressure_u($cP, $cAlpha, $cR0, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain2(new Output($out->n_meridian->value, $out->n_meridian->std_dev, $out->n_meridian->note), new Output($out->n_hoop->value, $out->n_hoop->std_dev, $out->n_hoop->note));
    }

    /** Uncertain `cone_pressure`. (C function `rm_platesshells_cone_pressure_f32_u`) */
    public static function conePressureF32Measured(Measured $p, Measured $alpha, Measured $r0): Uncertain2
    {
        $ffi = Native::ffi();
        $cP = Native::measured($ffi, $p, 'rm_measured_f32');
        $cAlpha = Native::measured($ffi, $alpha, 'rm_measured_f32');
        $cR0 = Native::measured($ffi, $r0, 'rm_measured_f32');
        $out = $ffi->new('RmPlatesshellsUncertain2_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_cone_pressure_f32_u($cP, $cAlpha, $cR0, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain2(new Output($out->n_meridian->value, $out->n_meridian->std_dev, $out->n_meridian->note), new Output($out->n_hoop->value, $out->n_hoop->std_dev, $out->n_hoop->note));
    }

    /** Uncertain `ellipsoid_pressure`. (C function `rm_platesshells_ellipsoid_pressure_u`) */
    public static function ellipsoidPressureMeasured(Measured $p, Measured $a, Measured $b, Measured $phi): Uncertain2
    {
        $ffi = Native::ffi();
        $cP = Native::measured($ffi, $p, 'rm_measured');
        $cA = Native::measured($ffi, $a, 'rm_measured');
        $cB = Native::measured($ffi, $b, 'rm_measured');
        $cPhi = Native::measured($ffi, $phi, 'rm_measured');
        $out = $ffi->new('RmPlatesshellsUncertain2');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_ellipsoid_pressure_u($cP, $cA, $cB, $cPhi, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain2(new Output($out->n_meridian->value, $out->n_meridian->std_dev, $out->n_meridian->note), new Output($out->n_hoop->value, $out->n_hoop->std_dev, $out->n_hoop->note));
    }

    /** Uncertain `ellipsoid_pressure`. (C function `rm_platesshells_ellipsoid_pressure_f32_u`) */
    public static function ellipsoidPressureF32Measured(Measured $p, Measured $a, Measured $b, Measured $phi): Uncertain2
    {
        $ffi = Native::ffi();
        $cP = Native::measured($ffi, $p, 'rm_measured_f32');
        $cA = Native::measured($ffi, $a, 'rm_measured_f32');
        $cB = Native::measured($ffi, $b, 'rm_measured_f32');
        $cPhi = Native::measured($ffi, $phi, 'rm_measured_f32');
        $out = $ffi->new('RmPlatesshellsUncertain2_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_ellipsoid_pressure_f32_u($cP, $cA, $cB, $cPhi, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain2(new Output($out->n_meridian->value, $out->n_meridian->std_dev, $out->n_meridian->note), new Output($out->n_hoop->value, $out->n_hoop->std_dev, $out->n_hoop->note));
    }

    /** Uncertain `torus_pressure`. (C function `rm_platesshells_torus_pressure_u`) */
    public static function torusPressureMeasured(Measured $p, Measured $a, Measured $r0, Measured $phi): Uncertain2
    {
        $ffi = Native::ffi();
        $cP = Native::measured($ffi, $p, 'rm_measured');
        $cA = Native::measured($ffi, $a, 'rm_measured');
        $cR0 = Native::measured($ffi, $r0, 'rm_measured');
        $cPhi = Native::measured($ffi, $phi, 'rm_measured');
        $out = $ffi->new('RmPlatesshellsUncertain2');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_torus_pressure_u($cP, $cA, $cR0, $cPhi, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain2(new Output($out->n_meridian->value, $out->n_meridian->std_dev, $out->n_meridian->note), new Output($out->n_hoop->value, $out->n_hoop->std_dev, $out->n_hoop->note));
    }

    /** Uncertain `torus_pressure`. (C function `rm_platesshells_torus_pressure_f32_u`) */
    public static function torusPressureF32Measured(Measured $p, Measured $a, Measured $r0, Measured $phi): Uncertain2
    {
        $ffi = Native::ffi();
        $cP = Native::measured($ffi, $p, 'rm_measured_f32');
        $cA = Native::measured($ffi, $a, 'rm_measured_f32');
        $cR0 = Native::measured($ffi, $r0, 'rm_measured_f32');
        $cPhi = Native::measured($ffi, $phi, 'rm_measured_f32');
        $out = $ffi->new('RmPlatesshellsUncertain2_f32');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_torus_pressure_f32_u($cP, $cA, $cR0, $cPhi, FFI::addr($out), FFI::addr($detail));
        Native::check($code, $detail);
        return new Uncertain2(new Output($out->n_meridian->value, $out->n_meridian->std_dev, $out->n_meridian->note), new Output($out->n_hoop->value, $out->n_hoop->std_dev, $out->n_hoop->note));
    }

    /** Propagation form of `circular_uniform`. 6 inputs, 5 outputs. (C function `rm_platesshells_circular_uniform_propagate`) */
    public static function circularUniformPropagate(Edge $edge, array $value, array $stdDev, ?array $corr = null): Propagation
    {
        $ffi = Native::ffi();
        $cValue = Native::floats($ffi, 'double', $value, 6, 'value');
        $cStd = Native::floats($ffi, 'double', $stdDev, 6, 'stdDev');
        $cCorr = $corr === null ? null : Native::matrix($ffi, $corr, 6);
        $outValue = $ffi->new('double[5]');
        $outStd = $ffi->new('double[5]');
        $outNote = $ffi->new('int32_t[5]');
        $outGrad = $ffi->new('double[30]');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_circular_uniform_propagate($edge->value, $cValue, $cStd, $cCorr, $outValue, $outStd, $outNote, $outGrad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagation($outValue, $outStd, $outNote, $outGrad, 5, 6);
    }

    /** Propagation form of `annular_uniform`. 7 inputs, 5 outputs. (C function `rm_platesshells_annular_uniform_propagate`) */
    public static function annularUniformPropagate(Edge $edge, array $value, array $stdDev, ?array $corr = null): Propagation
    {
        $ffi = Native::ffi();
        $cValue = Native::floats($ffi, 'double', $value, 7, 'value');
        $cStd = Native::floats($ffi, 'double', $stdDev, 7, 'stdDev');
        $cCorr = $corr === null ? null : Native::matrix($ffi, $corr, 7);
        $outValue = $ffi->new('double[5]');
        $outStd = $ffi->new('double[5]');
        $outNote = $ffi->new('int32_t[5]');
        $outGrad = $ffi->new('double[35]');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_annular_uniform_propagate($edge->value, $cValue, $cStd, $cCorr, $outValue, $outStd, $outNote, $outGrad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagation($outValue, $outStd, $outNote, $outGrad, 5, 7);
    }

    /** Propagation form of `annular_inner_load`. 7 inputs, 5 outputs. (C function `rm_platesshells_annular_inner_load_propagate`) */
    public static function annularInnerLoadPropagate(Edge $edge, array $value, array $stdDev, ?array $corr = null): Propagation
    {
        $ffi = Native::ffi();
        $cValue = Native::floats($ffi, 'double', $value, 7, 'value');
        $cStd = Native::floats($ffi, 'double', $stdDev, 7, 'stdDev');
        $cCorr = $corr === null ? null : Native::matrix($ffi, $corr, 7);
        $outValue = $ffi->new('double[5]');
        $outStd = $ffi->new('double[5]');
        $outNote = $ffi->new('int32_t[5]');
        $outGrad = $ffi->new('double[35]');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_annular_inner_load_propagate($edge->value, $cValue, $cStd, $cCorr, $outValue, $outStd, $outNote, $outGrad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagation($outValue, $outStd, $outNote, $outGrad, 5, 7);
    }

    /** Propagation form of `circular_point`. 6 inputs, 5 outputs. (C function `rm_platesshells_circular_point_propagate`) */
    public static function circularPointPropagate(Edge $edge, array $value, array $stdDev, ?array $corr = null): Propagation
    {
        $ffi = Native::ffi();
        $cValue = Native::floats($ffi, 'double', $value, 6, 'value');
        $cStd = Native::floats($ffi, 'double', $stdDev, 6, 'stdDev');
        $cCorr = $corr === null ? null : Native::matrix($ffi, $corr, 6);
        $outValue = $ffi->new('double[5]');
        $outStd = $ffi->new('double[5]');
        $outNote = $ffi->new('int32_t[5]');
        $outGrad = $ffi->new('double[30]');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_circular_point_propagate($edge->value, $cValue, $cStd, $cCorr, $outValue, $outStd, $outNote, $outGrad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagation($outValue, $outStd, $outNote, $outGrad, 5, 6);
    }

    /** Propagation form of `circular_patch`. 7 inputs, 5 outputs. (C function `rm_platesshells_circular_patch_propagate`) */
    public static function circularPatchPropagate(Edge $edge, array $value, array $stdDev, ?array $corr = null): Propagation
    {
        $ffi = Native::ffi();
        $cValue = Native::floats($ffi, 'double', $value, 7, 'value');
        $cStd = Native::floats($ffi, 'double', $stdDev, 7, 'stdDev');
        $cCorr = $corr === null ? null : Native::matrix($ffi, $corr, 7);
        $outValue = $ffi->new('double[5]');
        $outStd = $ffi->new('double[5]');
        $outNote = $ffi->new('int32_t[5]');
        $outGrad = $ffi->new('double[35]');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_circular_patch_propagate($edge->value, $cValue, $cStd, $cCorr, $outValue, $outStd, $outNote, $outGrad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagation($outValue, $outStd, $outNote, $outGrad, 5, 7);
    }

    /** Propagation form of `spherical_dome_weight`. 3 inputs, 2 outputs. (C function `rm_platesshells_spherical_dome_weight_propagate`) */
    public static function sphericalDomeWeightPropagate(array $value, array $stdDev, ?array $corr = null): Propagation
    {
        $ffi = Native::ffi();
        $cValue = Native::floats($ffi, 'double', $value, 3, 'value');
        $cStd = Native::floats($ffi, 'double', $stdDev, 3, 'stdDev');
        $cCorr = $corr === null ? null : Native::matrix($ffi, $corr, 3);
        $outValue = $ffi->new('double[2]');
        $outStd = $ffi->new('double[2]');
        $outNote = $ffi->new('int32_t[2]');
        $outGrad = $ffi->new('double[6]');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_spherical_dome_weight_propagate($cValue, $cStd, $cCorr, $outValue, $outStd, $outNote, $outGrad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagation($outValue, $outStd, $outNote, $outGrad, 2, 3);
    }

    /** Propagation form of `spherical_dome_snow`. 3 inputs, 2 outputs. (C function `rm_platesshells_spherical_dome_snow_propagate`) */
    public static function sphericalDomeSnowPropagate(array $value, array $stdDev, ?array $corr = null): Propagation
    {
        $ffi = Native::ffi();
        $cValue = Native::floats($ffi, 'double', $value, 3, 'value');
        $cStd = Native::floats($ffi, 'double', $stdDev, 3, 'stdDev');
        $cCorr = $corr === null ? null : Native::matrix($ffi, $corr, 3);
        $outValue = $ffi->new('double[2]');
        $outStd = $ffi->new('double[2]');
        $outNote = $ffi->new('int32_t[2]');
        $outGrad = $ffi->new('double[6]');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_spherical_dome_snow_propagate($cValue, $cStd, $cCorr, $outValue, $outStd, $outNote, $outGrad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagation($outValue, $outStd, $outNote, $outGrad, 2, 3);
    }

    /** Propagation form of `conical_roof_weight`. 3 inputs, 2 outputs. (C function `rm_platesshells_conical_roof_weight_propagate`) */
    public static function conicalRoofWeightPropagate(array $value, array $stdDev, ?array $corr = null): Propagation
    {
        $ffi = Native::ffi();
        $cValue = Native::floats($ffi, 'double', $value, 3, 'value');
        $cStd = Native::floats($ffi, 'double', $stdDev, 3, 'stdDev');
        $cCorr = $corr === null ? null : Native::matrix($ffi, $corr, 3);
        $outValue = $ffi->new('double[2]');
        $outStd = $ffi->new('double[2]');
        $outNote = $ffi->new('int32_t[2]');
        $outGrad = $ffi->new('double[6]');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_conical_roof_weight_propagate($cValue, $cStd, $cCorr, $outValue, $outStd, $outNote, $outGrad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagation($outValue, $outStd, $outNote, $outGrad, 2, 3);
    }

    /** Propagation form of `sphere_pressure`. 2 inputs, 2 outputs. (C function `rm_platesshells_sphere_pressure_propagate`) */
    public static function spherePressurePropagate(array $value, array $stdDev, ?array $corr = null): Propagation
    {
        $ffi = Native::ffi();
        $cValue = Native::floats($ffi, 'double', $value, 2, 'value');
        $cStd = Native::floats($ffi, 'double', $stdDev, 2, 'stdDev');
        $cCorr = $corr === null ? null : Native::matrix($ffi, $corr, 2);
        $outValue = $ffi->new('double[2]');
        $outStd = $ffi->new('double[2]');
        $outNote = $ffi->new('int32_t[2]');
        $outGrad = $ffi->new('double[4]');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_sphere_pressure_propagate($cValue, $cStd, $cCorr, $outValue, $outStd, $outNote, $outGrad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagation($outValue, $outStd, $outNote, $outGrad, 2, 2);
    }

    /** Propagation form of `cylinder_pressure`. 2 inputs, 2 outputs. (C function `rm_platesshells_cylinder_pressure_propagate`) */
    public static function cylinderPressurePropagate(array $value, array $stdDev, ?array $corr = null): Propagation
    {
        $ffi = Native::ffi();
        $cValue = Native::floats($ffi, 'double', $value, 2, 'value');
        $cStd = Native::floats($ffi, 'double', $stdDev, 2, 'stdDev');
        $cCorr = $corr === null ? null : Native::matrix($ffi, $corr, 2);
        $outValue = $ffi->new('double[2]');
        $outStd = $ffi->new('double[2]');
        $outNote = $ffi->new('int32_t[2]');
        $outGrad = $ffi->new('double[4]');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_cylinder_pressure_propagate($cValue, $cStd, $cCorr, $outValue, $outStd, $outNote, $outGrad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagation($outValue, $outStd, $outNote, $outGrad, 2, 2);
    }

    /** Propagation form of `cone_pressure`. 3 inputs, 2 outputs. (C function `rm_platesshells_cone_pressure_propagate`) */
    public static function conePressurePropagate(array $value, array $stdDev, ?array $corr = null): Propagation
    {
        $ffi = Native::ffi();
        $cValue = Native::floats($ffi, 'double', $value, 3, 'value');
        $cStd = Native::floats($ffi, 'double', $stdDev, 3, 'stdDev');
        $cCorr = $corr === null ? null : Native::matrix($ffi, $corr, 3);
        $outValue = $ffi->new('double[2]');
        $outStd = $ffi->new('double[2]');
        $outNote = $ffi->new('int32_t[2]');
        $outGrad = $ffi->new('double[6]');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_cone_pressure_propagate($cValue, $cStd, $cCorr, $outValue, $outStd, $outNote, $outGrad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagation($outValue, $outStd, $outNote, $outGrad, 2, 3);
    }

    /** Propagation form of `ellipsoid_pressure`. 4 inputs, 2 outputs. (C function `rm_platesshells_ellipsoid_pressure_propagate`) */
    public static function ellipsoidPressurePropagate(array $value, array $stdDev, ?array $corr = null): Propagation
    {
        $ffi = Native::ffi();
        $cValue = Native::floats($ffi, 'double', $value, 4, 'value');
        $cStd = Native::floats($ffi, 'double', $stdDev, 4, 'stdDev');
        $cCorr = $corr === null ? null : Native::matrix($ffi, $corr, 4);
        $outValue = $ffi->new('double[2]');
        $outStd = $ffi->new('double[2]');
        $outNote = $ffi->new('int32_t[2]');
        $outGrad = $ffi->new('double[8]');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_ellipsoid_pressure_propagate($cValue, $cStd, $cCorr, $outValue, $outStd, $outNote, $outGrad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagation($outValue, $outStd, $outNote, $outGrad, 2, 4);
    }

    /** Propagation form of `torus_pressure`. 4 inputs, 2 outputs. (C function `rm_platesshells_torus_pressure_propagate`) */
    public static function torusPressurePropagate(array $value, array $stdDev, ?array $corr = null): Propagation
    {
        $ffi = Native::ffi();
        $cValue = Native::floats($ffi, 'double', $value, 4, 'value');
        $cStd = Native::floats($ffi, 'double', $stdDev, 4, 'stdDev');
        $cCorr = $corr === null ? null : Native::matrix($ffi, $corr, 4);
        $outValue = $ffi->new('double[2]');
        $outStd = $ffi->new('double[2]');
        $outNote = $ffi->new('int32_t[2]');
        $outGrad = $ffi->new('double[8]');
        $detail = Native::detail($ffi);
        $code = $ffi->rm_platesshells_torus_pressure_propagate($cValue, $cStd, $cCorr, $outValue, $outStd, $outNote, $outGrad, FFI::addr($detail));
        Native::check($code, $detail);
        return Native::propagation($outValue, $outStd, $outNote, $outGrad, 2, 4);
    }

    /** A static text for a note. (C function `rm_platesshells_note_text`) */
    public static function noteText(int $note): string
    {
        $ffi = Native::ffi();
        return FFI::string($ffi->rm_platesshells_note_text($note));
    }
}
