import Dispatch
import Foundation
import XCTest

@testable import RiceMathDescriptiveStats

final class BehaviourTests: XCTestCase {
    func testMeanAndFloatForm() throws {
        XCTAssertEqual(try mean(data: [1, 2, 3, 6] as [Double]), 3.0)
        XCTAssertEqual(try mean(data: [Float(1), 2, 3, 6]), Float(3.0))
    }

    func testEmptyInputIsAnError() {
        XCTAssertThrowsError(try mean(data: [] as [Double])) { error in
            guard let e = error as? StatsError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "data")
            XCTAssertFalse(e.reason.isEmpty)
            XCTAssertEqual(e.position, 1)
        }
    }

    func testNoValueKind() {
        XCTAssertThrowsError(try pearson(x: [1, 1, 1] as [Double], y: [1, 2, 3] as [Double])) { error in
            XCTAssertEqual((error as? StatsError)?.kind, .noValue)
        }
    }

    func testLengthMismatchOfFlagsIsAnError() {
        XCTAssertThrowsError(try kaplanMeier(values: [1, 2, 3] as [Double], detected: [true], censoring: 0)) { error in
            XCTAssertEqual((error as? StatsError)?.field, "detected")
        }
    }

    func testWorkBuffersGrowByThemselves() throws {
        let x = (0..<300).map { Double(($0 * 7919) % 301) }
        let y = x.map { $0 * 0.5 + 1 }
        XCTAssertEqual(try hodgesLehmann(data: x) > 0, true)
        XCTAssertEqual(try spearman(x: x, y: y), 1.0, accuracy: 1e-12)
    }

    func testSortAndRank() throws {
        XCTAssertEqual(try sortValues(data: [3, 1, 2] as [Double]), [1, 2, 3])
        XCTAssertEqual(try rank(data: [10, 30, 20] as [Double], method: 0), [1, 3, 2])
    }

    func testFitReturnsCoefficients() throws {
        let fit = try polyFit(x: [0, 1, 2, 3, 4] as [Double], y: [1, 3, 5, 7, 9] as [Double], degree: 1, center: 0)
        XCTAssertEqual(fit.coef.count, 2)
        XCTAssertEqual(fit.coef[0], 1.0, accuracy: 1e-9)
        XCTAssertEqual(fit.coef[1], 2.0, accuracy: 1e-9)
    }

    func testRunningMomentsAgreeWithTheCall() throws {
        let data: [Double] = [2, 4, 4, 4, 5, 5, 7, 9]
        let state = try RunningMoments()
        for v in data { try state.push(x: v) }
        XCTAssertEqual(try state.count(), 8)
        XCTAssertEqual(try state.mean(), try mean(data: data), accuracy: 1e-12)
        let other = try RunningMoments()
        try other.pushArray(data: data)
        try state.merge(other: other)
        XCTAssertEqual(try state.count(), 16)
    }

    func testBiasFlag() throws {
        let data: [Double] = [1, 2, 3, 4]
        XCTAssertEqual(try variance(data: data, bias: false), 1.25, accuracy: 1e-12)
        XCTAssertEqual(try variance(data: data, bias: true), 5.0 / 3.0, accuracy: 1e-12)
    }

    func testVersion() {
        XCTAssertFalse(libraryVersion().isEmpty)
    }

    func testFourThreads() throws {
        let data = (0..<2000).map { Double($0 % 97) }
        let want = try mean(data: data)
        let wantVariance = try variance(data: data, bias: false)
        let failures = LockedCounter()
        DispatchQueue.concurrentPerform(iterations: 4) { _ in
            for _ in 0..<200 {
                let ok = (try? mean(data: data)) == want
                    && (try? variance(data: data, bias: false)) == wantVariance
                    && (try? mean(data: [] as [Double])) == nil
                if !ok { failures.add() }
            }
        }
        XCTAssertEqual(failures.value, 0)
    }
}

final class LockedCounter: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0
    func add() { lock.lock(); count += 1; lock.unlock() }
    var value: Int { lock.lock(); defer { lock.unlock() }; return count }
}
