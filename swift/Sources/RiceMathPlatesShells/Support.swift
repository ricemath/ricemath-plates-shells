// Copyright (c) 2026 Kevin J. Rice

import CRiceMathPlatesShells

/// The kind of an error of the C library.
public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1
    case nullPointer = 2
    case panic = 3
    case unknownError = 4
    case badStdDev = 5
    case badCorrelation = 6
    case unavailable = 7
}

/// The error that a call throws.
public struct PlatesError: Error, Sendable, CustomStringConvertible {
    /// The error kind.
    public let kind: ErrorKind
    /// The code of the C library: kind + 256 * (position + 1).
    public let code: Int32
    /// The name of the faulty input, or an empty text.
    public let field: String
    /// The reason, or an empty text.
    public let reason: String
    /// The index of the faulty argument, counted from 0, when the library gives it.
    public let position: Int?

    init(kind: ErrorKind, field: String, reason: String) {
        self.kind = kind
        self.code = kind.rawValue
        self.field = field
        self.reason = reason
        self.position = nil
    }

    init(code: Int32, detail: RmPlatesshellsErrorDetail) {
        let number = rm_platesshells_error_kind(code)
        self.kind = ErrorKind(rawValue: number) ?? .unknownError
        self.code = code
        self.field = text(of: detail.field)
        self.reason = text(of: detail.reason)
        self.position = code >> 8 > 0 ? Int(code >> 8) - 1 : nil
    }

    public var description: String {
        let name = String(cString: rm_platesshells_error_kind_name(code))
        return "\(name): \(field): \(reason)"
    }
}

private func text<T>(of tuple: T) -> String {
    withUnsafeBytes(of: tuple) { bytes in
        String(decoding: bytes.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func check(_ code: Int32, _ detail: RmPlatesshellsErrorDetail) throws {
    if code != 0 { throw PlatesError(code: code, detail: detail) }
}

func need(_ count: Int, _ expected: Int, _ field: String) throws {
    if count != expected {
        throw PlatesError(
            kind: .invalidInput, field: field, reason: "needs \(expected) numbers, got \(count)")
    }
}

/// The result of a propagate call: values, standard deviations and notes of each output.
public struct Propagation: Sendable, Equatable {
    public var values: [Double]
    public var stdDevs: [Double]
    public var notes: [Int32]
    /// The partial derivatives, row by row: one row for each output, one column for each input.
    public var gradient: [Double]
}

typealias PropagateCall = (
    UnsafePointer<Double>?, UnsafePointer<Double>?, UnsafePointer<Double>?,
    UnsafeMutablePointer<Double>, UnsafeMutablePointer<Double>, UnsafeMutablePointer<Int32>,
    UnsafeMutablePointer<Double>, UnsafeMutablePointer<RmPlatesshellsErrorDetail>
) -> Int32

func propagate(
    inputs: Int, outputs: Int, value: [Double], stdDev: [Double], corr: [[Double]]?,
    call: PropagateCall
) throws -> Propagation {
    try need(value.count, inputs, "value")
    try need(stdDev.count, inputs, "std_dev")
    var flat: [Double]?
    if let corr {
        guard corr.count == inputs, corr.allSatisfy({ $0.count == inputs }) else {
            throw PlatesError(
                kind: .badCorrelation, field: "corr", reason: "needs a square matrix of \(inputs)")
        }
        flat = corr.flatMap { $0 }
    }
    var result = Propagation(
        values: [Double](repeating: 0, count: outputs),
        stdDevs: [Double](repeating: 0, count: outputs),
        notes: [Int32](repeating: 0, count: outputs),
        gradient: [Double](repeating: 0, count: outputs * inputs))
    var detail = RmPlatesshellsErrorDetail()
    let code = call(
        value, stdDev, flat, &result.values, &result.stdDevs, &result.notes, &result.gradient,
        &detail)
    try check(code, detail)
    return result
}

/// The result of a series sum.
public struct SeriesResult: Sendable, Equatable {
    public var sum: Double
    public var terms: Int
}

private final class TermBox {
    let term: (Int) -> Double
    init(_ term: (Int) -> Double) {
        self.term = withoutActuallyEscaping(term) { $0 }
    }
}

private func series(
    _ term: (Int) -> Double,
    call: (RmPlatesshellsTermFn, UnsafeMutableRawPointer?, UnsafeMutablePointer<Double>,
        UnsafeMutablePointer<UInt32>, UnsafeMutablePointer<RmPlatesshellsErrorDetail>) -> Int32
) throws -> SeriesResult {
    var sum = 0.0
    var terms: UInt32 = 0
    var detail = RmPlatesshellsErrorDetail()
    let code = withoutActuallyEscaping(term) { escaping -> Int32 in
        let box = TermBox(escaping)
        return withExtendedLifetime(box) {
            let context = Unmanaged.passUnretained(box).toOpaque()
            return call(
                { index, context in
                    guard let context else { return .nan }
                    let box = Unmanaged<TermBox>.fromOpaque(context).takeUnretainedValue()
                    return box.term(Int(index))
                }, context, &sum, &terms, &detail)
        }
    }
    try check(code, detail)
    return SeriesResult(sum: sum, terms: Int(terms))
}

extension PlatesShells {
    /// The version of the C library.
    public static var version: String { String(cString: rm_platesshells_version()) }

    /// The kind of an error code.
    public static func errorKind(code: Int32) -> Int32 { rm_platesshells_error_kind(code) }

    /// The name of the kind of an error code.
    public static func errorKindName(code: Int32) -> String {
        String(cString: rm_platesshells_error_kind_name(code))
    }

    /// The text of a note code of a result with a standard deviation.
    public static func noteText(note: Int32) -> String {
        String(cString: rm_platesshells_note_text(note))
    }

    /// Sum a series term by term (method ST). `term` takes the index from 0.
    public static func seriesSumSt(
        maxTerms: Int, relTol: Double, term: (Int) -> Double
    ) throws -> SeriesResult {
        try series(term) { fn, ctx, sum, terms, detail in
            rm_platesshells_series_sum_st(
                fn, ctx, UInt32(clamping: maxTerms), relTol, sum, terms, detail)
        }
    }

    /// Sum a series with Aitken acceleration (method A2). `maxTerms` is at least 3.
    public static func seriesSumAitken(
        maxTerms: Int, relTol: Double, term: (Int) -> Double
    ) throws -> SeriesResult {
        try series(term) { fn, ctx, sum, terms, detail in
            rm_platesshells_series_sum_aitken(
                fn, ctx, UInt32(clamping: maxTerms), relTol, sum, terms, detail)
        }
    }
}
