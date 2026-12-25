// Copyright (c) 2026 Kevin J. Rice
namespace RiceMath.PlatesShells;

/// <summary>A plate: Young modulus, thickness and Poisson ratio.</summary>
public readonly record struct Plate(double E, double H, double Nu);

/// <summary>A plate with single precision numbers.</summary>
public readonly record struct PlateF32(float E, float H, float Nu);

/// <summary>Result Result5.</summary>
public readonly record struct Result5(double W, double Slope, double Mr, double Mt, double Shear);

/// <summary>Result Result5 in single precision.</summary>
public readonly record struct Result5F32(float W, float Slope, float Mr, float Mt, float Shear);

/// <summary>Result Result4.</summary>
public readonly record struct Result4(double W, double Slope, double Mx, double Qx);

/// <summary>Result Result4 in single precision.</summary>
public readonly record struct Result4F32(float W, float Slope, float Mx, float Qx);

/// <summary>Result Result2.</summary>
public readonly record struct Result2(double NMeridian, double NHoop);

/// <summary>Result Result2 in single precision.</summary>
public readonly record struct Result2F32(float NMeridian, float NHoop);

/// <summary>Result ResultMoments.</summary>
public readonly record struct ResultMoments(double W, double Mx, double My, double Mxy);

/// <summary>Result ResultMoments in single precision.</summary>
public readonly record struct ResultMomentsF32(float W, float Mx, float My, float Mxy);

/// <summary>Result of a circular plate under an off-centre force: deflection, radial, tangential and twisting moment.</summary>
public readonly record struct ResultOffcentre(double W, double Mr, double Mt, double Mrt);

/// <summary>Result ResultOffcentre in single precision.</summary>
public readonly record struct ResultOffcentreF32(float W, float Mr, float Mt, float Mrt);
