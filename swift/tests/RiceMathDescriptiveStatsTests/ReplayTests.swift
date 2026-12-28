import Foundation
import XCTest

@testable import RiceMathDescriptiveStats

/// Replay of the data that the Java tests replay, with the same tolerances.
final class ReplayTests: XCTestCase {
    private func samples() throws -> [String: [Double]] {
        var data: [String: [Double]] = ["empty": []]
        for row in try tableRows("tests/fixtures/samples.tsv") {
            data[row[0], default: []].append(number(row[2]))
        }
        return data
    }

    private func replay(float: Bool) throws {
        let file = float ? "tests/fixtures/values_f32.tsv" : "tests/fixtures/values.tsv"
        let table = float ? replayTable32 : replayTable64
        let data = try samples()
        var count = 0
        for row in try tableRows(file) {
            let at = "\(file): \(row.joined(separator: " "))"
            let variant = row[1].split(separator: "/", omittingEmptySubsequences: false).map(String.init)
            var slices: [[Double]] = []
            if variant[0] != "-" {
                for name in variant[0].split(separator: "+") {
                    let sample = try XCTUnwrap(data[String(name)], "\(at): no sample \(name)")
                    slices.append(sample)
                }
            }
            let options = row[2..<7].filter { $0 != "-" }.map(number)
            let reader = ReplayRow(slices: slices, options: options)
            let call = try XCTUnwrap(table[row[0]], "\(at): the package has no replay call")
            do {
                let result = try call(reader)
                XCTAssertEqual(row[7], "-", "\(at) expected an error")
                XCTAssertTrue(reader.isEmpty, "\(at) unused inputs")
                try compare(result, row: row, variant: variant, float: float, at: at)
            } catch let error as StatsError {
                let kind = error.kind == .invalidInput ? "InvalidInput:" + error.field
                    : error.kind == .noValue ? "NoValue" : "other"
                XCTAssertEqual(row[7], kind, "\(at) got \(error)")
                XCTAssertFalse(error.reason.isEmpty, "\(at) missing reason")
            }
            count += 1
        }
        XCTAssertGreaterThan(count, 3000, "Missing replay rows")
        print("\(file): \(count) rows within bounds")
    }

    private func compare(_ result: ReplayValue, row: [String], variant: [String], float: Bool, at: String) throws {
        let actual: Double
        switch result {
        case .scalar(let v): actual = v
        case .vector(let v): actual = v[try XCTUnwrap(Int(variant[1]), at)]
        case .fields(let f): actual = try XCTUnwrap(f(variant[1]), "\(at) no field")
        }
        let oracle = number(row[8])
        let bound = number(row[11]) * pow(2.0, float ? -23.0 : -52.0) * number(row[10])
        let same = actual == oracle || (actual.isNaN && oracle.isNaN) || abs(actual - oracle) <= bound
        XCTAssertTrue(same, "\(at) got \(actual) bound \(bound)")
        if row[12] != "-" {
            let reference = number(row[12])
            let near = actual == reference || (actual.isNaN && reference.isNaN)
                || abs(actual - reference) <= bound + abs(reference - oracle)
            XCTAssertTrue(near, "\(at) route X")
        }
    }

    func testReplayDouble() throws { try replay(float: false) }

    func testReplayFloat() throws { try replay(float: true) }
}
