import Foundation
import XCTest

/// Every function of the C headers has a call in the wrapper or a line with a reason.
final class CoverageTests: XCTestCase {
    private func headerNames() throws -> [String] {
        let header = try readText("capi/include/ricemath_descriptive_stats.h")
        let regex = try NSRegularExpression(pattern: "\\b(rm_stats_[a-z0-9_]+)\\s*\\(")
        let range = NSRange(header.startIndex..., in: header)
        let names = regex.matches(in: header, range: range).compactMap { m -> String? in
            Range(m.range(at: 1), in: header).map { String(header[$0]) }
        }
        return Array(Set(names)).sorted()
    }

    private func wrapperText() throws -> String {
        let folder = repositoryRoot.appendingPathComponent("swift/Sources/RiceMathDescriptiveStats")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
        return try files.filter { $0.hasSuffix(".swift") }.sorted().map { try readText("swift/Sources/RiceMathDescriptiveStats/\($0)") }.joined()
    }

    func testEveryFunctionHasACallOrAReason() throws {
        let names = try headerNames()
        XCTAssertFalse(names.isEmpty, "the headers have no function")
        let wrapper = try wrapperText()
        var reasons: [String: String] = [:]
        for line in try readText("swift/not-in-this-package.tsv").split(separator: "\n") {
            let parts = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(parts.count, 2, "bad line of not-in-this-package.tsv: \(line)")
            if parts.count == 2 { reasons[parts[0]] = parts[1] }
        }
        var missing: [String] = []
        for name in names where !wrapper.contains("\(name)(") && reasons[name] == nil {
            missing.append(name)
        }
        XCTAssertEqual(missing, [], "functions with no Swift call and no reason: \(missing)")
        for name in reasons.keys where wrapper.contains("\(name)(") {
            XCTFail("\(name) has a call and a line in not-in-this-package.tsv")
        }
        for (name, reason) in reasons.sorted(by: { $0.key < $1.key }) {
            print("not in this package: \(name): \(reason)")
        }
    }

    func testFunctionsWithNoReplayData() throws {
        var seen = Set<String>()
        for file in ["values.tsv", "values_f32.tsv"] {
            for row in try tableRows("tests/fixtures/\(file)") { seen.insert("rm_stats_" + row[0]) }
        }
        XCTAssertFalse(seen.isEmpty, "the replay data is empty")
        for name in try headerNames() where !name.hasSuffix("_f32") && !seen.contains(name) {
            print("no replay data: \(name): the replay files have no row for it")
        }
    }
}
