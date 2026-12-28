// DO NOT EDIT: written by tools/gen_swift.py from the C header.

import CRiceMathDescriptiveStats

/// The kind of an error of the C library.
public enum StatsErrorKind: Int32, Sendable {
    /// The input is not valid.
    case invalidInput = 1
    /// The inputs are valid but have no value.
    case noValue = 2
    /// A required pointer was null.
    case nullPointer = 3
    /// The library caught an internal panic.
    case panic = 4
    /// The library found an error that this package does not know.
    case unknownError = 5
}

/// An error of a calculation, with the position and name of the failing input.
public struct StatsError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: StatsErrorKind
    /// The 1-based position of the failing parameter, or 0.
    public let position: Int
    /// The name of the failing input, or an empty text.
    public let field: String
    /// The reason in plain words, or an empty text.
    public let reason: String
    /// The expected count, when the library gives one.
    public let expected: UInt64?
    /// The found count, when the library gives one.
    public let found: UInt64?
    /// The index of the failing value, when the library gives one.
    public let index: UInt64?
    /// The expected value, when the library gives one.
    public let expectedValue: Double?
    /// The found value, when the library gives one.
    public let foundValue: Double?

    init(kind: StatsErrorKind, field: String, reason: String) {
        self.kind = kind
        position = 0
        self.field = field
        self.reason = reason
        expected = nil
        found = nil
        index = nil
        expectedValue = nil
        foundValue = nil
    }

    init(code: Int32, detail: RmStatsErrorDetail) {
        kind = StatsErrorKind(rawValue: code & 0xff) ?? .unknownError
        position = Int(code >> 8)
        field = text(detail.field)
        reason = text(detail.reason)
        let set = detail.set
        expected = set & RM_STATS_DETAIL_EXPECTED != 0 ? detail.expected : nil
        found = set & RM_STATS_DETAIL_FOUND != 0 ? detail.found : nil
        index = set & RM_STATS_DETAIL_INDEX != 0 ? detail.index : nil
        expectedValue = set & RM_STATS_DETAIL_EXPECTED_VALUE != 0 ? detail.expected_value : nil
        foundValue = set & RM_STATS_DETAIL_FOUND_VALUE != 0 ? detail.found_value : nil
    }

    /// A short text with the kind, the name of the input and the reason.
    public var description: String {
        "\(kind): \(field) \(reason)"
    }
}

/// The version of the C library.
public func libraryVersion() -> String {
    String(cString: rm_stats_version())
}

func text<T>(_ tuple: T) -> String {
    withUnsafeBytes(of: tuple) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func check(_ code: Int32, _ detail: RmStatsErrorDetail) throws {
    if code != 0 {
        throw StatsError(code: code, detail: detail)
    }
}

func requireLength(_ have: Int, _ want: Int, _ field: String) throws {
    if have != want {
        throw StatsError(kind: .invalidInput, field: field, reason: "has the wrong length")
    }
}

func growWork(_ code: Int32, _ detail: RmStatsErrorDetail, _ names: [String], _ lens: inout [Int])
    -> Bool {
    guard code & 0xff == 1, text(detail.reason).contains("short") else { return false }
    let name = text(detail.field)
    guard let at = names.firstIndex(of: name), lens[at] < (1 << 28) else { return false }
    lens[at] *= 2
    return true
}

func withIn<E, R>(_ array: [E], _ body: (UnsafePointer<E>, Int) -> R) -> R {
    if array.isEmpty {
        let dummy = UnsafeMutablePointer<E>.allocate(capacity: 1)
        defer { dummy.deallocate() }
        return body(UnsafePointer(dummy), 0)
    }
    return array.withUnsafeBufferPointer { body($0.baseAddress!, $0.count) }
}

func withMut<E, R>(_ array: inout [E], _ body: (UnsafeMutablePointer<E>, Int) -> R) -> R {
    if array.isEmpty {
        let dummy = UnsafeMutablePointer<E>.allocate(capacity: 1)
        defer { dummy.deallocate() }
        return body(dummy, 0)
    }
    return array.withUnsafeMutableBufferPointer { body($0.baseAddress!, $0.count) }
}
