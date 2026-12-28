// Copyright (c) 2026 Kevin J. Rice

import Foundation
import RiceMathPlatesShells
import XCTest

private final class Tally: @unchecked Sendable {
    private let lock = NSLock()
    private var bad = 0
    func fail() { lock.lock(); bad += 1; lock.unlock() }
    var failures: Int { lock.lock(); defer { lock.unlock() }; return bad }
}

final class ErrorTests: XCTestCase {
    func testInvalidInputNamesTheField() {
        XCTAssertThrowsError(try PlatesShells.spherePressure(p: 100.0, radius: -1.0)) { error in
            guard let e = error as? PlatesError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "radius")
            XCTAssertFalse(e.reason.isEmpty)
            XCTAssertEqual(e.position, 1)
        }
    }

    func testWrongArrayLengthIsInvalidInput() {
        let plate = Plate(e: 12, h: 1, nu: 0.3)
        XCTAssertThrowsError(
            try PlatesShells.levyClamped(plate: plate, size: [2], q: 1, at: [1, 0], terms: 5)
        ) { error in
            XCTAssertEqual((error as? PlatesError)?.field, "size")
        }
        XCTAssertThrowsError(
            try PlatesShells.annularUniformEdges(
                plate: plate, edges: [.clamped], a: 1, b: 0.2, q: 1, r: 0.5))
    }

    func testBadStandardDeviationAndCorrelation() {
        let exact = Measured.exact
        XCTAssertThrowsError(
            try PlatesShells.spherePressure(
                p: Measured(value: 1, stdDev: -1), radius: exact(2))
        ) { XCTAssertEqual(($0 as? PlatesError)?.kind, .badStdDev) }
        XCTAssertThrowsError(
            try PlatesShells.circularUniformPropagate(
                edge: .clamped, value: [12, 1, 0.3, 2, 3, 0.7], stdDev: [Double](repeating: 0, count: 6),
                corr: [[1.0]])
        ) { XCTAssertEqual(($0 as? PlatesError)?.kind, .badCorrelation) }
    }

    func testNearLimitNoteKeepsTheResult() throws {
        let plate = MeasuredPlate(e: .exact(12), h: .exact(1), nu: .exact(0.3))
        let near = try PlatesShells.circularUniform(
            plate: plate, edge: .clamped, a: .exact(2), q: .exact(3),
            r: Measured(value: 1.99, stdDev: 0.01))
        XCTAssertNotEqual(near.w.note, 0)
        XCTAssertTrue(near.w.isAvailable)
        XCTAssertGreaterThan(near.w.stdDev, 0)
        XCTAssertFalse(PlatesShells.noteText(note: near.w.note).isEmpty)
        let exact = try PlatesShells.circularUniform(
            plate: plate, edge: .clamped, a: .exact(2), q: .exact(3), r: .exact(0.7))
        XCTAssertEqual(exact.w.stdDev, 0)
        XCTAssertEqual(exact.w.note, 0)
    }

    func testVersionAndKindNames() {
        XCTAssertFalse(PlatesShells.version.isEmpty)
        XCTAssertEqual(PlatesShells.errorKindName(code: 1), "invalid_input")
        XCTAssertEqual(PlatesShells.errorKind(code: 1 + 256 * 3), 1)
    }

    func testSeriesSums() throws {
        let st = try PlatesShells.seriesSumSt(maxTerms: 200, relTol: 1e-12) { pow(2.0, -Double($0)) }
        XCTAssertEqual(st.sum, 2, accuracy: 1e-11)
        let aitken = try PlatesShells.seriesSumAitken(maxTerms: 200, relTol: 1e-12) {
            pow(2.0, -Double($0))
        }
        XCTAssertEqual(aitken.sum, 2, accuracy: 1e-12)
        XCTAssertGreaterThanOrEqual(aitken.terms, 3)
        XCTAssertThrowsError(try PlatesShells.seriesSumAitken(maxTerms: 2, relTol: 1e-12) { _ in 1 })
    }

    func testFourThreadsAgree() throws {
        let plate = Plate(e: 210e9, h: 0.01, nu: 0.3)
        let want = try PlatesShells.circularUniform(plate: plate, edge: .clamped, a: 0.5, q: 1e4, r: 0.2)
        let tally = Tally()
        let group = DispatchGroup()
        for thread in 0..<4 {
            group.enter()
            Thread.detachNewThread {
                for _ in 0..<500 {
                    let got = try? PlatesShells.circularUniform(
                        plate: plate, edge: .clamped, a: 0.5, q: 1e4, r: 0.2)
                    let sum = try? PlatesShells.seriesSumSt(maxTerms: 100, relTol: 1e-10) {
                        pow(2.0, -Double($0 + thread))
                    }
                    if got != want || sum == nil { tally.fail() }
                }
                group.leave()
            }
        }
        group.wait()
        XCTAssertEqual(tally.failures, 0)
    }
}
