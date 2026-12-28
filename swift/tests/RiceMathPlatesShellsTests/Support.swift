// Copyright (c) 2026 Kevin J. Rice

import Foundation

struct UnknownFunction: Error { let name: String }

/// Helpers of the tests: the repository root and the reading of the data files.
enum Data {
    /// The root of the repository, found from the place of this file.
    static let root: URL = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().deletingLastPathComponent()

    /// The lines of a file under the root. A missing file throws, so the test fails.
    static func lines(_ path: String) throws -> [String] {
        let text = try String(contentsOf: root.appendingPathComponent(path), encoding: .utf8)
        return text.split(separator: "\n", omittingEmptySubsequences: true).map(String.init)
    }

    /// The data rows of a table: no comment and no header.
    static func rows(_ path: String) throws -> [[String]] {
        try lines(path).filter { !$0.hasPrefix("#") && !$0.hasPrefix("function") }
            .map { $0.split(separator: "\t", omittingEmptySubsequences: false).map(String.init) }
    }

    static func number(_ text: String) -> Double {
        switch text.lowercased() {
        case "nan": return .nan
        case "inf": return .infinity
        case "-inf": return -.infinity
        default: return Double(text) ?? .nan
        }
    }

    static func numbers(_ text: String) -> [Double] { text.split(separator: ",").map { number(String($0)) } }
}
