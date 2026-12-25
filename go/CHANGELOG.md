# Changelog

All notable changes to this module are in this file. The form follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

Each release is the git tag `go/v<version>`.

## Unreleased

- Plates: add `CircularOffcentre`, a round plate under one force away from the centre.

## [0.1.2]

First Go release.

- Plates: `NewPlate`, `CircularUniform`, `CircularPoint`, `CircularPatch`, `AnnularUniform`, `AnnularInnerLoad`.
- Rectangular plates: `NavierUniform`, `NavierPatch`, `NavierPoint`, `LevySimplySupported`, `LevyClamped`.
- Shells: `SpherePressure`, `CylinderPressure`, `ConePressure`, `EllipsoidPressure`, `TorusPressure`, `SphericalDomeWeight`, `SphericalDomeSnow`, `ConicalRoofWeight`.
- Cylinder edge bending: `CylinderEdge`.
- The error type `InvalidInputError` and the sentinel `ErrInvalidInput`.
