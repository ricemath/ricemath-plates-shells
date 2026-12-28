// Copyright (c) 2026 Kevin J. Rice

import RiceMathPlatesShells
import XCTest

/// Calls by the name of the data files. `a` holds the inputs of one row.
enum Calls {
    static func plain64(_ name: String, _ edge: Edge, _ a: [Double]) throws -> [Double]? {
        let p = a.count >= 3 ? Plate(e: a[0], h: a[1], nu: a[2]) : Plate(e: 1, h: 1, nu: 0)
        let S = PlatesShells.self
        switch name {
        case "circular_uniform": return try S.circularUniform(plate: p, edge: edge, a: a[3], q: a[4], r: a[5]).components
        case "annular_uniform": return try S.annularUniform(plate: p, edge: edge, a: a[3], b: a[4], q: a[5], r: a[6]).components
        case "annular_inner_load": return try S.annularInnerLoad(plate: p, edge: edge, a: a[3], b: a[4], p: a[5], r: a[6]).components
        case "circular_point": return try S.circularPoint(plate: p, edge: edge, a: a[3], p: a[4], r: a[5]).components
        case "circular_patch": return try S.circularPatch(plate: p, edge: edge, a: a[3], q: a[4], c: a[5], r: a[6]).components
        case "cylinder_edge": return try S.cylinderEdge(plate: p, radius: a[3], loads: [a[4], a[5]], x: a[6]).components
        case "spherical_dome_weight": return try S.sphericalDomeWeight(g: a[0], radius: a[1], phi: a[2]).components
        case "spherical_dome_snow": return try S.sphericalDomeSnow(s: a[0], radius: a[1], phi: a[2]).components
        case "conical_roof_weight": return try S.conicalRoofWeight(g: a[0], alpha: a[1], s: a[2]).components
        case "levy_simply_supported": return try S.levySimplySupported(plate: p, size: [a[3], a[4]], q: a[5], at: [a[6], a[7]], terms: Int(a[8])).components
        case "levy_clamped": return try S.levyClamped(plate: p, size: [a[3], a[4]], q: a[5], at: [a[6], a[7]], terms: Int(a[8])).components
        case "circular_offcentre": return try S.circularOffcentre(plate: p, edge: edge, a: a[3], p: a[4], c: a[5], at: [a[6], a[7]], terms: Int(a[8])).components
        case "sphere_pressure": return try S.spherePressure(p: a[0], radius: a[1]).components
        case "cylinder_pressure": return try S.cylinderPressure(p: a[0], radius: a[1]).components
        case "cone_pressure": return try S.conePressure(p: a[0], alpha: a[1], r0: a[2]).components
        case "ellipsoid_pressure": return try S.ellipsoidPressure(p: a[0], a: a[1], b: a[2], phi: a[3]).components
        case "torus_pressure": return try S.torusPressure(p: a[0], a: a[1], r0: a[2], phi: a[3]).components
        case "navier_uniform": return try S.navierUniform(plate: p, size: [a[3], a[4]], q: a[5], at: [a[6], a[7]], terms: Int(a[8])).components
        case "navier_patch": return try S.navierPatch(plate: p, size: [a[3], a[4]], q: a[5], patch: [a[6], a[7], a[8], a[9]], at: [a[10], a[11]], terms: Int(a[12])).components
        case "navier_point": return try S.navierPoint(plate: p, size: [a[3], a[4]], p: a[5], load: [a[6], a[7]], at: [a[8], a[9]], terms: Int(a[10])).components
        default: return nil
        }
    }

    static func plain32(_ name: String, _ edge: Edge, _ d: [Double]) throws -> [Double]? {
        let a = d.map { Float($0) }
        let p = a.count >= 3 ? PlateF32(e: a[0], h: a[1], nu: a[2]) : PlateF32(e: 1, h: 1, nu: 0)
        let S = PlatesShells.self
        switch name {
        case "circular_uniform": return try S.circularUniform(plate: p, edge: edge, a: a[3], q: a[4], r: a[5]).components
        case "annular_uniform": return try S.annularUniform(plate: p, edge: edge, a: a[3], b: a[4], q: a[5], r: a[6]).components
        case "annular_inner_load": return try S.annularInnerLoad(plate: p, edge: edge, a: a[3], b: a[4], p: a[5], r: a[6]).components
        case "circular_point": return try S.circularPoint(plate: p, edge: edge, a: a[3], p: a[4], r: a[5]).components
        case "circular_patch": return try S.circularPatch(plate: p, edge: edge, a: a[3], q: a[4], c: a[5], r: a[6]).components
        case "cylinder_edge": return try S.cylinderEdge(plate: p, radius: a[3], loads: [a[4], a[5]], x: a[6]).components
        case "spherical_dome_weight": return try S.sphericalDomeWeight(g: a[0], radius: a[1], phi: a[2]).components
        case "spherical_dome_snow": return try S.sphericalDomeSnow(s: a[0], radius: a[1], phi: a[2]).components
        case "conical_roof_weight": return try S.conicalRoofWeight(g: a[0], alpha: a[1], s: a[2]).components
        case "levy_simply_supported": return try S.levySimplySupported(plate: p, size: [a[3], a[4]], q: a[5], at: [a[6], a[7]], terms: Int(d[8])).components
        case "levy_clamped": return try S.levyClamped(plate: p, size: [a[3], a[4]], q: a[5], at: [a[6], a[7]], terms: Int(d[8])).components
        case "circular_offcentre": return try S.circularOffcentre(plate: p, edge: edge, a: a[3], p: a[4], c: a[5], at: [a[6], a[7]], terms: Int(d[8])).components
        case "sphere_pressure": return try S.spherePressure(p: a[0], radius: a[1]).components
        case "cylinder_pressure": return try S.cylinderPressure(p: a[0], radius: a[1]).components
        case "cone_pressure": return try S.conePressure(p: a[0], alpha: a[1], r0: a[2]).components
        case "ellipsoid_pressure": return try S.ellipsoidPressure(p: a[0], a: a[1], b: a[2], phi: a[3]).components
        case "torus_pressure": return try S.torusPressure(p: a[0], a: a[1], r0: a[2], phi: a[3]).components
        case "navier_uniform": return try S.navierUniform(plate: p, size: [a[3], a[4]], q: a[5], at: [a[6], a[7]], terms: Int(d[8])).components
        case "navier_patch": return try S.navierPatch(plate: p, size: [a[3], a[4]], q: a[5], patch: [a[6], a[7], a[8], a[9]], at: [a[10], a[11]], terms: Int(d[12])).components
        case "navier_point": return try S.navierPoint(plate: p, size: [a[3], a[4]], p: a[5], load: [a[6], a[7]], at: [a[8], a[9]], terms: Int(d[10])).components
        default: return nil
        }
    }
}

final class ReplayTests: XCTestCase {
    /// Rows of the main tables are replayed in both precisions at the bound of the row.
    func replay(_ file: String, f32: Bool) throws {
        let ulp = f32 ? Double(Float.ulpOfOne) : Double.ulpOfOne
        var rows = 0, errors = 0, routeX = 0
        var names = Set<String>()
        for c in try Data.rows(file) where c[0] != "plate" {
            let edge: Edge = c[1] == "clamped" ? .clamped : .simplySupported
            let id = "\(c[0]):\(c[1]):\(c[2]):\(c[4]):\(f32)"
            let inputs = c[3].split(separator: ",").map { Data.number(String($0)) }
            do {
                let result = f32 ? try Calls.plain32(c[0], edge, inputs) : try Calls.plain64(c[0], edge, inputs)
                guard let values = result else { return XCTFail("unknown function \(c[0])") }
                XCTAssertEqual(c[5], "-", "\(id) expected a refusal")
                let got = values[Int(c[4]) ?? 0]
                let expected = Data.number(c[6])
                let bound = Data.number(c[8]) * ulp * Data.number(c[7])
                XCTAssertTrue(got.isFinite && abs(got - expected) <= bound, "\(id) got=\(got) expected=\(expected)")
                if c[9] != "-" {
                    let x = Data.number(c[9])
                    XCTAssertTrue(abs(got - x) <= bound + abs(x - expected), "\(id) route X")
                    routeX += 1
                }
            } catch let error as PlatesError {
                XCTAssertNotEqual(c[5], "-", "\(id) unexpected \(error)")
                XCTAssertEqual(error.kind, .invalidInput, id)
                XCTAssertEqual(error.field, c[5].split(separator: ":").last.map(String.init), id)
                XCTAssertFalse(error.reason.isEmpty, id)
                errors += 1
            }
            rows += 1
            names.insert(c[0])
        }
        XCTAssertGreaterThan(names.count, 15, "functions replayed in \(file)")
        XCTAssertTrue(rows > 1000 && errors > 0 && routeX > 0, "replay coverage of \(file)")
        print("replay \(file): \(rows) rows, \(errors) errors, \(routeX) route X, \(names.count) functions")
    }

    func testReplayDouble() throws { try replay("tests/fixtures/cases.tsv", f32: false) }
    func testReplayFloat() throws { try replay("tests/fixtures/cases_f32.tsv", f32: true) }

    func testReplayOffcentre() throws {
        var rows = 0
        for c in try Data.rows("tests/data/circular_offcentre.tsv") where c[0] == "circular_offcentre" {
            let edge: Edge = c[1] == "clamped" ? .clamped : .simplySupported
            let a = Data.numbers(c[3])
            let r = try PlatesShells.circularOffcentre(
                plate: Plate(e: a[0], h: a[1], nu: a[2]), edge: edge, a: a[3], p: a[4], c: a[5],
                at: [a[6], a[7]], terms: Int(a[8]))
            let got = r.components[Int(c[4]) ?? 0]
            XCTAssertLessThanOrEqual(abs(got - Data.number(c[6])), Data.number(c[8]) * Double.ulpOfOne * Data.number(c[7]), "\(c)")
            rows += 1
        }
        XCTAssertGreaterThan(rows, 100)
    }

    func annular(_ text: String) -> AnnularEdge {
        switch text {
        case "ss": return .simplySupported
        case "clamped": return .clamped
        case "guided": return .guided
        default: return .free
        }
    }

    func levy(_ text: String) -> LevyEdge {
        switch text {
        case "ss": return .simplySupported
        case "clamped": return .clamped
        default: return .free
        }
    }

    func testReplayAnnularEdges() throws {
        for (file, f32) in [("annular_edges", false), ("annular_edges_f32", true)] {
            var rows = 0
            let ulp = f32 ? Double(Float.ulpOfOne) : Double.ulpOfOne
            for f in try Data.rows("tests/data/\(file).tsv") {
                let edges = f[1].split(separator: ",").map { annular(String($0)) }
                let a = Data.numbers(f[3])
                let ring = f[0] == "annular_ring"
                let values: [Double]
                if f32 {
                    let b = a.map { Float($0) }
                    let p = PlateF32(e: b[0], h: b[1], nu: b[2])
                    values = ring
                        ? try PlatesShells.annularRing(plate: p, edges: edges, a: b[3], b: b[4], p: b[5], c: b[6], r: b[7]).components
                        : try PlatesShells.annularUniformEdges(plate: p, edges: edges, a: b[3], b: b[4], q: b[5], r: b[7]).components
                } else {
                    let p = Plate(e: a[0], h: a[1], nu: a[2])
                    values = ring
                        ? try PlatesShells.annularRing(plate: p, edges: edges, a: a[3], b: a[4], p: a[5], c: a[6], r: a[7]).components
                        : try PlatesShells.annularUniformEdges(plate: p, edges: edges, a: a[3], b: a[4], q: a[5], r: a[7]).components
                }
                let got = values[Int(f[4]) ?? 0]
                let bound = Data.number(f[8]) * ulp * Data.number(f[7])
                XCTAssertTrue(got.isFinite && abs(got - Data.number(f[6])) <= bound, "\(f) got=\(got)")
                rows += 1
            }
            XCTAssertGreaterThan(rows, 1000, file)
        }
    }

    func testReplayLevyEdges() throws {
        var rows = 0
        for f in try Data.rows("tests/data/levy_edges.tsv") {
            let edges = [levy(f[1]), levy(f[2])]
            let a = Data.numbers(f[3])
            let p = Plate(e: a[0], h: a[1], nu: a[2])
            let at = [Data.number(f[4]), Data.number(f[5])]
            let terms = Int(f[6]) ?? 0
            let S = PlatesShells.self
            let r: [Double]
            switch f[0] {
            case "uniform":
                r = try S.levyEdgesUniform(plate: p, edges: edges, size: [a[3], a[4]], q: a[5], at: at, terms: terms).components
            case "hydrostatic":
                r = try S.levyEdgesHydrostatic(plate: p, edges: edges, size: [a[3], a[4]], q: [a[5], a[6]], at: at, terms: terms).components
            default:
                r = try S.levyEdgesPoint(plate: p, edges: edges, size: [a[3], a[4]], p: a[5], loadAt: [a[6], a[7]], at: at, terms: terms).components
            }
            let got = r[Int(f[7]) ?? 0]
            XCTAssertTrue(got.isFinite && abs(got - Data.number(f[8])) <= 1e-10 * Data.number(f[9]), "\(f) got=\(got)")
            rows += 1
        }
        XCTAssertGreaterThan(rows, 1000)
    }

    func testLevyFloatAgreesWithDouble() throws {
        let e = [LevyEdge.clamped, .free]
        let d = try PlatesShells.levyEdgesUniform(plate: Plate(e: 12, h: 1, nu: 0.3), edges: e, size: [2, 3], q: 1, at: [1, 0]).w
        let f = try PlatesShells.levyEdgesUniform(plate: PlateF32(e: 12, h: 1, nu: 0.3), edges: e, size: [2, 3], q: 1, at: [1, 0]).w
        XCTAssertLessThanOrEqual(abs(d - Double(f)), 1e-4 * abs(d))
    }

    /// The uncertain value and standard deviation, and the propagated gradient, at the table bound.
    func testReplayUncertain() throws {
        var rows = 0
        for c in try Data.rows("tests/data/uncertain_reference.tsv") where c[0] != "plate" {
            let edge: Edge = c[1] == "clamped" ? .clamped : .simplySupported
            let v = Data.numbers(c[2]), s = Data.numbers(c[3])
            let index = Int(c[4]) ?? 0
            let m = zip(v, s).map { Measured(value: $0, stdDev: $1) }
            let out = try uncertain(c[0], edge, m)[index]
            XCTAssertTrue(close(out.value, Data.number(c[5])), "\(c[0]) value")
            XCTAssertTrue(close(out.stdDev, Data.number(c[7])), "\(c[0]) std_dev")
            let plain = try Calls.plain64(c[0], edge, v)?[index]
            XCTAssertEqual(plain?.bitPattern, out.value.bitPattern, "\(c[0]) value bits")
            let g = Data.numbers(c[6])
            let result = try propagate(c[0], edge, v, s)
            XCTAssertEqual(result.values[index].bitPattern, out.value.bitPattern, "\(c[0]) propagate value")
            let row = Array(result.gradient[(index * v.count)..<((index + 1) * v.count)])
            XCTAssertEqual(row.count, g.count)
            for (x, y) in zip(row, g) { XCTAssertTrue(close(x, y) || abs(x - y) < 1e-12, "\(c[0]) gradient") }
            rows += 1
        }
        XCTAssertGreaterThan(rows, 50)
    }

    func close(_ got: Double, _ want: Double) -> Bool {
        abs(got - want) <= 1e-9 * max(abs(want), 1e-12) + 1e-300
    }

    func uncertain(_ name: String, _ edge: Edge, _ m: [Measured]) throws -> [MeasuredOut] {
        let p = m.count >= 3 ? MeasuredPlate(e: m[0], h: m[1], nu: m[2]) : MeasuredPlate(e: m[0], h: m[0], nu: m[0])
        let S = PlatesShells.self
        func five(_ r: Uncertain5) -> [MeasuredOut] { [r.w, r.slope, r.mr, r.mt, r.shear] }
        func two(_ r: Uncertain2) -> [MeasuredOut] { [r.nMeridian, r.nHoop] }
        switch name {
        case "circular_uniform": return five(try S.circularUniform(plate: p, edge: edge, a: m[3], q: m[4], r: m[5]))
        case "circular_point": return five(try S.circularPoint(plate: p, edge: edge, a: m[3], p: m[4], r: m[5]))
        case "circular_patch": return five(try S.circularPatch(plate: p, edge: edge, a: m[3], q: m[4], c: m[5], r: m[6]))
        case "annular_uniform": return five(try S.annularUniform(plate: p, edge: edge, a: m[3], b: m[4], q: m[5], r: m[6]))
        case "annular_inner_load": return five(try S.annularInnerLoad(plate: p, edge: edge, a: m[3], b: m[4], p: m[5], r: m[6]))
        case "sphere_pressure": return two(try S.spherePressure(p: m[0], radius: m[1]))
        case "cylinder_pressure": return two(try S.cylinderPressure(p: m[0], radius: m[1]))
        case "cone_pressure": return two(try S.conePressure(p: m[0], alpha: m[1], r0: m[2]))
        case "ellipsoid_pressure": return two(try S.ellipsoidPressure(p: m[0], a: m[1], b: m[2], phi: m[3]))
        case "torus_pressure": return two(try S.torusPressure(p: m[0], a: m[1], r0: m[2], phi: m[3]))
        case "spherical_dome_weight": return two(try S.sphericalDomeWeight(g: m[0], radius: m[1], phi: m[2]))
        case "spherical_dome_snow": return two(try S.sphericalDomeSnow(s: m[0], radius: m[1], phi: m[2]))
        case "conical_roof_weight": return two(try S.conicalRoofWeight(g: m[0], alpha: m[1], s: m[2]))
        default: throw UnknownFunction(name: name)
        }
    }

    func propagate(_ name: String, _ edge: Edge, _ v: [Double], _ s: [Double]) throws -> Propagation {
        let S = PlatesShells.self
        switch name {
        case "circular_uniform": return try S.circularUniformPropagate(edge: edge, value: v, stdDev: s)
        case "circular_point": return try S.circularPointPropagate(edge: edge, value: v, stdDev: s)
        case "circular_patch": return try S.circularPatchPropagate(edge: edge, value: v, stdDev: s)
        case "annular_uniform": return try S.annularUniformPropagate(edge: edge, value: v, stdDev: s)
        case "annular_inner_load": return try S.annularInnerLoadPropagate(edge: edge, value: v, stdDev: s)
        case "sphere_pressure": return try S.spherePressurePropagate(value: v, stdDev: s)
        case "cylinder_pressure": return try S.cylinderPressurePropagate(value: v, stdDev: s)
        case "cone_pressure": return try S.conePressurePropagate(value: v, stdDev: s)
        case "ellipsoid_pressure": return try S.ellipsoidPressurePropagate(value: v, stdDev: s)
        case "torus_pressure": return try S.torusPressurePropagate(value: v, stdDev: s)
        case "spherical_dome_weight": return try S.sphericalDomeWeightPropagate(value: v, stdDev: s)
        case "spherical_dome_snow": return try S.sphericalDomeSnowPropagate(value: v, stdDev: s)
        case "conical_roof_weight": return try S.conicalRoofWeightPropagate(value: v, stdDev: s)
        default: throw UnknownFunction(name: name)
        }
    }

    /// A function with no replay data is named with its reason. It is not a failure.
    func testNamesTheFunctionsWithNoReplayData() throws {
        let replayed = Set(try Data.rows("tests/fixtures/cases.tsv").map { $0[0] })
            .union(try Data.rows("tests/data/annular_edges.tsv").map { $0[0] })
            .union(["levy_edges_uniform", "levy_edges_hydrostatic", "levy_edges_point", "circular_offcentre"])
        let names = try CoverageTests.headerNames().filter { name in
            !name.hasSuffix("_f32") && !name.hasSuffix("_u") && !name.hasSuffix("_propagate")
        }
        let direct: Set<String> = ["error_kind", "error_kind_name", "note_text", "series_sum_aitken", "series_sum_st", "version"]
        for name in names where !replayed.contains(name) {
            let reason = direct.contains(name) ? "no reference table; ErrorTests checks it directly" : "the reference tables have no row for it"
            print("no replay data: rm_platesshells_\(name): \(reason)")
        }
    }
}
