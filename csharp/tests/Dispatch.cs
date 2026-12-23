// Copyright (c) 2026 Kevin J. Rice
using RiceMath.PlatesShells;

namespace RiceMath.PlatesShells.Tests;

internal static class Dispatch
{
    /// <summary>Calls the function of a replay row and returns its result numbers.</summary>
    internal static double[] Calculate(string name, bool f32, Edge edge, double[] a)
    {
        switch (name)
        {
            case "circular_uniform":
                if (!f32)
                {
                    var plate = new Plate(a[0], a[1], a[2]);
                    var r = PlatesShells.CircularUniform(plate, edge, a[3], a[4], a[5]);
                    return new double[] { r.W, r.Slope, r.Mr, r.Mt, r.Shear };
                }

                if (f32)
                {
                    var plate = new PlateF32((float)a[0], (float)a[1], (float)a[2]);
                    var r = PlatesShells.CircularUniform(plate, edge, (float)a[3], (float)a[4], (float)a[5]);
                    return new double[] { r.W, r.Slope, r.Mr, r.Mt, r.Shear };
                }

                break;

            case "annular_uniform":
                if (!f32)
                {
                    var plate = new Plate(a[0], a[1], a[2]);
                    var r = PlatesShells.AnnularUniform(plate, edge, a[3], a[4], a[5], a[6]);
                    return new double[] { r.W, r.Slope, r.Mr, r.Mt, r.Shear };
                }

                if (f32)
                {
                    var plate = new PlateF32((float)a[0], (float)a[1], (float)a[2]);
                    var r = PlatesShells.AnnularUniform(plate, edge, (float)a[3], (float)a[4], (float)a[5], (float)a[6]);
                    return new double[] { r.W, r.Slope, r.Mr, r.Mt, r.Shear };
                }

                break;

            case "annular_inner_load":
                if (!f32)
                {
                    var plate = new Plate(a[0], a[1], a[2]);
                    var r = PlatesShells.AnnularInnerLoad(plate, edge, a[3], a[4], a[5], a[6]);
                    return new double[] { r.W, r.Slope, r.Mr, r.Mt, r.Shear };
                }

                if (f32)
                {
                    var plate = new PlateF32((float)a[0], (float)a[1], (float)a[2]);
                    var r = PlatesShells.AnnularInnerLoad(plate, edge, (float)a[3], (float)a[4], (float)a[5], (float)a[6]);
                    return new double[] { r.W, r.Slope, r.Mr, r.Mt, r.Shear };
                }

                break;

            case "circular_point":
                if (!f32)
                {
                    var plate = new Plate(a[0], a[1], a[2]);
                    var r = PlatesShells.CircularPoint(plate, edge, a[3], a[4], a[5]);
                    return new double[] { r.W, r.Slope, r.Mr, r.Mt, r.Shear };
                }

                if (f32)
                {
                    var plate = new PlateF32((float)a[0], (float)a[1], (float)a[2]);
                    var r = PlatesShells.CircularPoint(plate, edge, (float)a[3], (float)a[4], (float)a[5]);
                    return new double[] { r.W, r.Slope, r.Mr, r.Mt, r.Shear };
                }

                break;

            case "circular_patch":
                if (!f32)
                {
                    var plate = new Plate(a[0], a[1], a[2]);
                    var r = PlatesShells.CircularPatch(plate, edge, a[3], a[4], a[5], a[6]);
                    return new double[] { r.W, r.Slope, r.Mr, r.Mt, r.Shear };
                }

                if (f32)
                {
                    var plate = new PlateF32((float)a[0], (float)a[1], (float)a[2]);
                    var r = PlatesShells.CircularPatch(plate, edge, (float)a[3], (float)a[4], (float)a[5], (float)a[6]);
                    return new double[] { r.W, r.Slope, r.Mr, r.Mt, r.Shear };
                }

                break;

            case "cylinder_edge":
                if (!f32)
                {
                    var plate = new Plate(a[0], a[1], a[2]);
                    var r = PlatesShells.CylinderEdge(plate, a[3], new double[] { a[4], a[5] }, a[6]);
                    return new double[] { r.W, r.Slope, r.Mx, r.Qx };
                }

                if (f32)
                {
                    var plate = new PlateF32((float)a[0], (float)a[1], (float)a[2]);
                    var r = PlatesShells.CylinderEdge(plate, (float)a[3], new float[] { (float)a[4], (float)a[5] }, (float)a[6]);
                    return new double[] { r.W, r.Slope, r.Mx, r.Qx };
                }

                break;

            case "spherical_dome_weight":
                if (!f32)
                {
                    var r = PlatesShells.SphericalDomeWeight(a[0], a[1], a[2]);
                    return new double[] { r.NMeridian, r.NHoop };
                }

                if (f32)
                {
                    var r = PlatesShells.SphericalDomeWeight((float)a[0], (float)a[1], (float)a[2]);
                    return new double[] { r.NMeridian, r.NHoop };
                }

                break;

            case "spherical_dome_snow":
                if (!f32)
                {
                    var r = PlatesShells.SphericalDomeSnow(a[0], a[1], a[2]);
                    return new double[] { r.NMeridian, r.NHoop };
                }

                if (f32)
                {
                    var r = PlatesShells.SphericalDomeSnow((float)a[0], (float)a[1], (float)a[2]);
                    return new double[] { r.NMeridian, r.NHoop };
                }

                break;

            case "conical_roof_weight":
                if (!f32)
                {
                    var r = PlatesShells.ConicalRoofWeight(a[0], a[1], a[2]);
                    return new double[] { r.NMeridian, r.NHoop };
                }

                if (f32)
                {
                    var r = PlatesShells.ConicalRoofWeight((float)a[0], (float)a[1], (float)a[2]);
                    return new double[] { r.NMeridian, r.NHoop };
                }

                break;

            case "levy_simply_supported":
                if (!f32)
                {
                    var plate = new Plate(a[0], a[1], a[2]);
                    var r = PlatesShells.LevySimplySupported(plate, new double[] { a[3], a[4] }, a[5], new double[] { a[6], a[7] }, (uint)a[8]);
                    return new double[] { r.W, r.Mx, r.My, r.Mxy };
                }

                if (f32)
                {
                    var plate = new PlateF32((float)a[0], (float)a[1], (float)a[2]);
                    var r = PlatesShells.LevySimplySupported(plate, new float[] { (float)a[3], (float)a[4] }, (float)a[5], new float[] { (float)a[6], (float)a[7] }, (uint)a[8]);
                    return new double[] { r.W, r.Mx, r.My, r.Mxy };
                }

                break;

            case "levy_clamped":
                if (!f32)
                {
                    var plate = new Plate(a[0], a[1], a[2]);
                    var r = PlatesShells.LevyClamped(plate, new double[] { a[3], a[4] }, a[5], new double[] { a[6], a[7] }, (uint)a[8]);
                    return new double[] { r.W, r.Mx, r.My, r.Mxy };
                }

                if (f32)
                {
                    var plate = new PlateF32((float)a[0], (float)a[1], (float)a[2]);
                    var r = PlatesShells.LevyClamped(plate, new float[] { (float)a[3], (float)a[4] }, (float)a[5], new float[] { (float)a[6], (float)a[7] }, (uint)a[8]);
                    return new double[] { r.W, r.Mx, r.My, r.Mxy };
                }

                break;

            case "sphere_pressure":
                if (!f32)
                {
                    var r = PlatesShells.SpherePressure(a[0], a[1]);
                    return new double[] { r.NMeridian, r.NHoop };
                }

                if (f32)
                {
                    var r = PlatesShells.SpherePressure((float)a[0], (float)a[1]);
                    return new double[] { r.NMeridian, r.NHoop };
                }

                break;

            case "cylinder_pressure":
                if (!f32)
                {
                    var r = PlatesShells.CylinderPressure(a[0], a[1]);
                    return new double[] { r.NMeridian, r.NHoop };
                }

                if (f32)
                {
                    var r = PlatesShells.CylinderPressure((float)a[0], (float)a[1]);
                    return new double[] { r.NMeridian, r.NHoop };
                }

                break;

            case "cone_pressure":
                if (!f32)
                {
                    var r = PlatesShells.ConePressure(a[0], a[1], a[2]);
                    return new double[] { r.NMeridian, r.NHoop };
                }

                if (f32)
                {
                    var r = PlatesShells.ConePressure((float)a[0], (float)a[1], (float)a[2]);
                    return new double[] { r.NMeridian, r.NHoop };
                }

                break;

            case "ellipsoid_pressure":
                if (!f32)
                {
                    var r = PlatesShells.EllipsoidPressure(a[0], a[1], a[2], a[3]);
                    return new double[] { r.NMeridian, r.NHoop };
                }

                if (f32)
                {
                    var r = PlatesShells.EllipsoidPressure((float)a[0], (float)a[1], (float)a[2], (float)a[3]);
                    return new double[] { r.NMeridian, r.NHoop };
                }

                break;

            case "torus_pressure":
                if (!f32)
                {
                    var r = PlatesShells.TorusPressure(a[0], a[1], a[2], a[3]);
                    return new double[] { r.NMeridian, r.NHoop };
                }

                if (f32)
                {
                    var r = PlatesShells.TorusPressure((float)a[0], (float)a[1], (float)a[2], (float)a[3]);
                    return new double[] { r.NMeridian, r.NHoop };
                }

                break;

            case "navier_uniform":
                if (!f32)
                {
                    var plate = new Plate(a[0], a[1], a[2]);
                    var r = PlatesShells.NavierUniform(plate, new double[] { a[3], a[4] }, a[5], new double[] { a[6], a[7] }, (uint)a[8]);
                    return new double[] { r.W, r.Mx, r.My, r.Mxy };
                }

                if (f32)
                {
                    var plate = new PlateF32((float)a[0], (float)a[1], (float)a[2]);
                    var r = PlatesShells.NavierUniform(plate, new float[] { (float)a[3], (float)a[4] }, (float)a[5], new float[] { (float)a[6], (float)a[7] }, (uint)a[8]);
                    return new double[] { r.W, r.Mx, r.My, r.Mxy };
                }

                break;

            case "navier_patch":
                if (!f32)
                {
                    var plate = new Plate(a[0], a[1], a[2]);
                    var r = PlatesShells.NavierPatch(plate, new double[] { a[3], a[4] }, a[5], new double[] { a[6], a[7], a[8], a[9] }, new double[] { a[10], a[11] }, (uint)a[12]);
                    return new double[] { r.W, r.Mx, r.My, r.Mxy };
                }

                if (f32)
                {
                    var plate = new PlateF32((float)a[0], (float)a[1], (float)a[2]);
                    var r = PlatesShells.NavierPatch(plate, new float[] { (float)a[3], (float)a[4] }, (float)a[5], new float[] { (float)a[6], (float)a[7], (float)a[8], (float)a[9] }, new float[] { (float)a[10], (float)a[11] }, (uint)a[12]);
                    return new double[] { r.W, r.Mx, r.My, r.Mxy };
                }

                break;

            case "navier_point":
                if (!f32)
                {
                    var plate = new Plate(a[0], a[1], a[2]);
                    var r = PlatesShells.NavierPoint(plate, new double[] { a[3], a[4] }, a[5], new double[] { a[6], a[7] }, new double[] { a[8], a[9] }, (uint)a[10]);
                    return new double[] { r.W, r.Mx, r.My, r.Mxy };
                }

                if (f32)
                {
                    var plate = new PlateF32((float)a[0], (float)a[1], (float)a[2]);
                    var r = PlatesShells.NavierPoint(plate, new float[] { (float)a[3], (float)a[4] }, (float)a[5], new float[] { (float)a[6], (float)a[7] }, new float[] { (float)a[8], (float)a[9] }, (uint)a[10]);
                    return new double[] { r.W, r.Mx, r.My, r.Mxy };
                }

                break;

        }

        throw new InvalidOperationException("Unknown replay function " + name);
    }
}
