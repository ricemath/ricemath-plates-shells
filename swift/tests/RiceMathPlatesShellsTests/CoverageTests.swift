// Copyright (c) 2026 Kevin J. Rice

import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    /// The function names of the C headers, read when the test runs.
    static func headerNames() throws -> [String] {
        let pattern = try NSRegularExpression(pattern: "rm_platesshells_([a-z0-9_]+)\\(")
        var names = Set<String>()
        for file in ["ricemath_platesshells.h", "ricemath_platesshells_uncertain.h"] {
            let text = try Data.lines("capi/include/\(file)").joined(separator: "\n")
            let range = NSRange(text.startIndex..., in: text)
            for match in pattern.matches(in: text, range: range) {
                if let r = Range(match.range(at: 1), in: text) { names.insert(String(text[r])) }
            }
        }
        return names.sorted()
    }

    /// The names that have no call in `source` and no line in `reasons`.
    static func missing(names: [String], source: String, reasons: [String]) -> [String] {
        names.filter { !source.contains("rm_platesshells_\($0)(") && !reasons.contains($0) }
    }

    static func sources() throws -> String {
        let folder = Data.root.appendingPathComponent("swift/Sources/RiceMathPlatesShells")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
            .filter { $0.hasSuffix(".swift") }.sorted()
        return try files.map {
            try String(contentsOf: folder.appendingPathComponent($0), encoding: .utf8)
        }.joined(separator: "\n")
    }

    static func reasonNames() throws -> [String] {
        try Data.lines("swift/not-in-this-package.tsv").filter { !$0.hasPrefix("#") }.map {
            String($0.split(separator: "\t").first ?? "").replacingOccurrences(
                of: "rm_platesshells_", with: "")
        }
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try Self.headerNames()
        XCTAssertFalse(names.isEmpty, "the headers have no function name")
        let absent = Self.missing(names: names, source: try Self.sources(), reasons: try Self.reasonNames())
        XCTAssertTrue(absent.isEmpty, "no Swift call and no reason for: \(absent)")
    }

    func testAFunctionWithNoCallIsNamed() throws {
        let absent = Self.missing(
            names: ["circular_uniform", "a_new_function"], source: try Self.sources(), reasons: [])
        XCTAssertEqual(absent, ["a_new_function"])
        let excused = Self.missing(
            names: ["a_new_function"], source: "", reasons: ["a_new_function"])
        XCTAssertTrue(excused.isEmpty)
    }

    func testThePageHasNoPreparationLineAndNamesEveryFunction() throws {
        let page = try Data.lines("swift/README.md").joined(separator: "\n")
        XCTAssertFalse(page.contains("package: in preparation"))
        let reasons = try Self.reasonNames()
        for name in try Self.headerNames() {
            // The forms of this language come with its own task.
            if reasons.contains(name) { continue }
            var base = name
            for suffix in ["_propagate", "_u", "_f32"] where base.hasSuffix(suffix) {
                base.removeLast(suffix.count)
            }
            let parts = base.split(separator: "_").map(String.init)
            let camel = parts[0] + parts.dropFirst().map { $0.capitalized }.joined()
            XCTAssertTrue(page.contains("`\(camel)`"), "the page has no line for \(camel)")
        }
    }
}
