// DO NOT EDIT: written by tools/gen_swift.py from the C headers.
// Copyright (c) 2026 Kevin J. Rice

import CRiceMathPlatesShells

/// A number with a standard deviation, in double precision.
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double

    public init(value: Double, stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }

    /// A number with no uncertainty.
    public static func exact(_ value: Double) -> Measured {
        Measured(value: value, stdDev: 0)
    }

    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

/// A number with a standard deviation, in single precision.
public struct MeasuredF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float

    public init(value: Float, stdDev: Float) {
        self.value = value
        self.stdDev = stdDev
    }

    /// A number with no uncertainty.
    public static func exact(_ value: Float) -> MeasuredF32 {
        MeasuredF32(value: value, stdDev: 0)
    }

    var c: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}

/// A result with its standard deviation and note, in double precision.
public struct MeasuredOut: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public var note: Int32

    init(_ c: rm_measured_out) {
        value = c.value
        stdDev = c.std_dev
        note = c.note
    }

    /// True when the value and the standard deviation can be used.
    public var isAvailable: Bool { note & 255 != 2 }
}

/// A result with its standard deviation and note, in single precision.
public struct MeasuredOutF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public var note: Int32

    init(_ c: rm_measured_out_f32) {
        value = c.value
        stdDev = c.std_dev
        note = c.note
    }

    /// True when the value and the standard deviation can be used.
    public var isAvailable: Bool { note & 255 != 2 }
}

/// An edge of a solid or annular round plate.
public enum Edge: Int32, Sendable {
    case simplySupported = 0
    case clamped = 1
}

/// An edge of an annular plate, in the order of the C library.
public enum AnnularEdge: Int32, Sendable {
    case simplySupported = 0
    case clamped = 1
    case guided = 2
    case free = 3
}

/// An edge of a Levy plate, in the order of the C library.
public enum LevyEdge: Int32, Sendable {
    case simplySupported = 0
    case clamped = 1
    case free = 2
}

/// The C struct `RmPlatesshellsPlate`.
public struct Plate: Sendable, Equatable {
    public var e: Double
    public var h: Double
    public var nu: Double

    public init(e: Double, h: Double, nu: Double) {
        self.e = e
        self.h = h
        self.nu = nu
    }

    var c: RmPlatesshellsPlate { RmPlatesshellsPlate(e: e, h: h, nu: nu) }
}


/// The C struct `RmPlatesshellsPlate_f32`.
public struct PlateF32: Sendable, Equatable {
    public var e: Float
    public var h: Float
    public var nu: Float

    public init(e: Float, h: Float, nu: Float) {
        self.e = e
        self.h = h
        self.nu = nu
    }

    var c: RmPlatesshellsPlate_f32 { RmPlatesshellsPlate_f32(e: e, h: h, nu: nu) }
}


/// The C struct `RmPlatesshellsResult5`.
public struct Result5: Sendable, Equatable {
    public var w: Double
    public var slope: Double
    public var mr: Double
    public var mt: Double
    public var shear: Double

    public init(w: Double, slope: Double, mr: Double, mt: Double, shear: Double) {
        self.w = w
        self.slope = slope
        self.mr = mr
        self.mt = mt
        self.shear = shear
    }

    init(_ c: RmPlatesshellsResult5) {
        w = c.w
        slope = c.slope
        mr = c.mr
        mt = c.mt
        shear = c.shear
    }

    /// The values in the order of the fields.
    public var components: [Double] { [Double(w), Double(slope), Double(mr), Double(mt), Double(shear)] }
}


/// The C struct `RmPlatesshellsResult5_f32`.
public struct Result5F32: Sendable, Equatable {
    public var w: Float
    public var slope: Float
    public var mr: Float
    public var mt: Float
    public var shear: Float

    public init(w: Float, slope: Float, mr: Float, mt: Float, shear: Float) {
        self.w = w
        self.slope = slope
        self.mr = mr
        self.mt = mt
        self.shear = shear
    }

    init(_ c: RmPlatesshellsResult5_f32) {
        w = c.w
        slope = c.slope
        mr = c.mr
        mt = c.mt
        shear = c.shear
    }

    /// The values in the order of the fields.
    public var components: [Double] { [Double(w), Double(slope), Double(mr), Double(mt), Double(shear)] }
}


/// The C struct `RmPlatesshellsResult4`.
public struct Result4: Sendable, Equatable {
    public var w: Double
    public var slope: Double
    public var mx: Double
    public var qx: Double

    public init(w: Double, slope: Double, mx: Double, qx: Double) {
        self.w = w
        self.slope = slope
        self.mx = mx
        self.qx = qx
    }

    init(_ c: RmPlatesshellsResult4) {
        w = c.w
        slope = c.slope
        mx = c.mx
        qx = c.qx
    }

    /// The values in the order of the fields.
    public var components: [Double] { [Double(w), Double(slope), Double(mx), Double(qx)] }
}


/// The C struct `RmPlatesshellsResult4_f32`.
public struct Result4F32: Sendable, Equatable {
    public var w: Float
    public var slope: Float
    public var mx: Float
    public var qx: Float

    public init(w: Float, slope: Float, mx: Float, qx: Float) {
        self.w = w
        self.slope = slope
        self.mx = mx
        self.qx = qx
    }

    init(_ c: RmPlatesshellsResult4_f32) {
        w = c.w
        slope = c.slope
        mx = c.mx
        qx = c.qx
    }

    /// The values in the order of the fields.
    public var components: [Double] { [Double(w), Double(slope), Double(mx), Double(qx)] }
}


/// The C struct `RmPlatesshellsResultOffcentre`.
public struct ResultOffcentre: Sendable, Equatable {
    public var w: Double
    public var mr: Double
    public var mt: Double
    public var mrt: Double

    public init(w: Double, mr: Double, mt: Double, mrt: Double) {
        self.w = w
        self.mr = mr
        self.mt = mt
        self.mrt = mrt
    }

    init(_ c: RmPlatesshellsResultOffcentre) {
        w = c.w
        mr = c.mr
        mt = c.mt
        mrt = c.mrt
    }

    /// The values in the order of the fields.
    public var components: [Double] { [Double(w), Double(mr), Double(mt), Double(mrt)] }
}


/// The C struct `RmPlatesshellsResultOffcentre_f32`.
public struct ResultOffcentreF32: Sendable, Equatable {
    public var w: Float
    public var mr: Float
    public var mt: Float
    public var mrt: Float

    public init(w: Float, mr: Float, mt: Float, mrt: Float) {
        self.w = w
        self.mr = mr
        self.mt = mt
        self.mrt = mrt
    }

    init(_ c: RmPlatesshellsResultOffcentre_f32) {
        w = c.w
        mr = c.mr
        mt = c.mt
        mrt = c.mrt
    }

    /// The values in the order of the fields.
    public var components: [Double] { [Double(w), Double(mr), Double(mt), Double(mrt)] }
}


/// The C struct `RmPlatesshellsResult2`.
public struct Result2: Sendable, Equatable {
    public var nMeridian: Double
    public var nHoop: Double

    public init(nMeridian: Double, nHoop: Double) {
        self.nMeridian = nMeridian
        self.nHoop = nHoop
    }

    init(_ c: RmPlatesshellsResult2) {
        nMeridian = c.n_meridian
        nHoop = c.n_hoop
    }

    /// The values in the order of the fields.
    public var components: [Double] { [Double(nMeridian), Double(nHoop)] }
}


/// The C struct `RmPlatesshellsResult2_f32`.
public struct Result2F32: Sendable, Equatable {
    public var nMeridian: Float
    public var nHoop: Float

    public init(nMeridian: Float, nHoop: Float) {
        self.nMeridian = nMeridian
        self.nHoop = nHoop
    }

    init(_ c: RmPlatesshellsResult2_f32) {
        nMeridian = c.n_meridian
        nHoop = c.n_hoop
    }

    /// The values in the order of the fields.
    public var components: [Double] { [Double(nMeridian), Double(nHoop)] }
}


/// The C struct `RmPlatesshellsResultMoments`.
public struct ResultMoments: Sendable, Equatable {
    public var w: Double
    public var mx: Double
    public var my: Double
    public var mxy: Double

    public init(w: Double, mx: Double, my: Double, mxy: Double) {
        self.w = w
        self.mx = mx
        self.my = my
        self.mxy = mxy
    }

    init(_ c: RmPlatesshellsResultMoments) {
        w = c.w
        mx = c.mx
        my = c.my
        mxy = c.mxy
    }

    /// The values in the order of the fields.
    public var components: [Double] { [Double(w), Double(mx), Double(my), Double(mxy)] }
}


/// The C struct `RmPlatesshellsResultMoments_f32`.
public struct ResultMomentsF32: Sendable, Equatable {
    public var w: Float
    public var mx: Float
    public var my: Float
    public var mxy: Float

    public init(w: Float, mx: Float, my: Float, mxy: Float) {
        self.w = w
        self.mx = mx
        self.my = my
        self.mxy = mxy
    }

    init(_ c: RmPlatesshellsResultMoments_f32) {
        w = c.w
        mx = c.mx
        my = c.my
        mxy = c.mxy
    }

    /// The values in the order of the fields.
    public var components: [Double] { [Double(w), Double(mx), Double(my), Double(mxy)] }
}


/// The C struct `RmPlatesshellsPlate_ratio`.
public struct Plate_ratio: Sendable, Equatable {
    public var e: rm_ratio
    public var h: rm_ratio
    public var nu: rm_ratio

    public init(e: rm_ratio, h: rm_ratio, nu: rm_ratio) {
        self.e = e
        self.h = h
        self.nu = nu
    }

    var c: RmPlatesshellsPlate_ratio { RmPlatesshellsPlate_ratio(e: e, h: h, nu: nu) }
}


/// The C struct `RmPlatesshellsPlate_i64`.
public struct Plate_i64: Sendable, Equatable {
    public var e: int64_t
    public var h: int64_t
    public var nu: int64_t

    public init(e: int64_t, h: int64_t, nu: int64_t) {
        self.e = e
        self.h = h
        self.nu = nu
    }

    var c: RmPlatesshellsPlate_i64 { RmPlatesshellsPlate_i64(e: e, h: h, nu: nu) }
}


/// The C struct `RmPlatesshellsMeasuredPlate`.
public struct MeasuredPlate: Sendable, Equatable {
    public var e: Measured
    public var h: Measured
    public var nu: Measured

    public init(e: Measured, h: Measured, nu: Measured) {
        self.e = e
        self.h = h
        self.nu = nu
    }

    var c: RmPlatesshellsMeasuredPlate { RmPlatesshellsMeasuredPlate(e: e.c, h: h.c, nu: nu.c) }
}


/// The C struct `RmPlatesshellsUncertain2`.
public struct Uncertain2: Sendable, Equatable {
    public var nMeridian: MeasuredOut
    public var nHoop: MeasuredOut

    public init(nMeridian: MeasuredOut, nHoop: MeasuredOut) {
        self.nMeridian = nMeridian
        self.nHoop = nHoop
    }

    init(_ c: RmPlatesshellsUncertain2) {
        nMeridian = MeasuredOut(c.n_meridian)
        nHoop = MeasuredOut(c.n_hoop)
    }
}


/// The C struct `RmPlatesshellsUncertain5`.
public struct Uncertain5: Sendable, Equatable {
    public var w: MeasuredOut
    public var slope: MeasuredOut
    public var mr: MeasuredOut
    public var mt: MeasuredOut
    public var shear: MeasuredOut

    public init(w: MeasuredOut, slope: MeasuredOut, mr: MeasuredOut, mt: MeasuredOut, shear: MeasuredOut) {
        self.w = w
        self.slope = slope
        self.mr = mr
        self.mt = mt
        self.shear = shear
    }

    init(_ c: RmPlatesshellsUncertain5) {
        w = MeasuredOut(c.w)
        slope = MeasuredOut(c.slope)
        mr = MeasuredOut(c.mr)
        mt = MeasuredOut(c.mt)
        shear = MeasuredOut(c.shear)
    }
}


/// The C struct `RmPlatesshellsMeasuredPlate_f32`.
public struct MeasuredPlateF32: Sendable, Equatable {
    public var e: MeasuredF32
    public var h: MeasuredF32
    public var nu: MeasuredF32

    public init(e: MeasuredF32, h: MeasuredF32, nu: MeasuredF32) {
        self.e = e
        self.h = h
        self.nu = nu
    }

    var c: RmPlatesshellsMeasuredPlate_f32 { RmPlatesshellsMeasuredPlate_f32(e: e.c, h: h.c, nu: nu.c) }
}


/// The C struct `RmPlatesshellsUncertain2_f32`.
public struct Uncertain2F32: Sendable, Equatable {
    public var nMeridian: MeasuredOutF32
    public var nHoop: MeasuredOutF32

    public init(nMeridian: MeasuredOutF32, nHoop: MeasuredOutF32) {
        self.nMeridian = nMeridian
        self.nHoop = nHoop
    }

    init(_ c: RmPlatesshellsUncertain2_f32) {
        nMeridian = MeasuredOutF32(c.n_meridian)
        nHoop = MeasuredOutF32(c.n_hoop)
    }
}


/// The C struct `RmPlatesshellsUncertain5_f32`.
public struct Uncertain5F32: Sendable, Equatable {
    public var w: MeasuredOutF32
    public var slope: MeasuredOutF32
    public var mr: MeasuredOutF32
    public var mt: MeasuredOutF32
    public var shear: MeasuredOutF32

    public init(w: MeasuredOutF32, slope: MeasuredOutF32, mr: MeasuredOutF32, mt: MeasuredOutF32, shear: MeasuredOutF32) {
        self.w = w
        self.slope = slope
        self.mr = mr
        self.mt = mt
        self.shear = shear
    }

    init(_ c: RmPlatesshellsUncertain5_f32) {
        w = MeasuredOutF32(c.w)
        slope = MeasuredOutF32(c.slope)
        mr = MeasuredOutF32(c.mr)
        mt = MeasuredOutF32(c.mt)
        shear = MeasuredOutF32(c.shear)
    }
}
