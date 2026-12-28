import Foundation

/// A value that a replay row compares.
enum ReplayValue: Sendable {
    case scalar(Double)
    case fields(@Sendable (String) -> Double?)
    case vector([Double])
}

/// The slices and numbers of one row of the replay data, read in the order of the signature.
final class ReplayRow {
    private var slices: [[Double]]
    private var options: [Double]

    init(slices: [[Double]], options: [Double]) {
        self.slices = slices
        self.options = options
    }

    var isEmpty: Bool { slices.isEmpty && options.isEmpty }

    func slice64() -> [Double] { slices.removeFirst() }
    func slice32() -> [Float] { slices.removeFirst().map { Float($0) } }
    func real64() -> Double { options.removeFirst() }
    func real32() -> Float { Float(options.removeFirst()) }
    func int() -> Int { Int(options.removeFirst()) }
    func uint64() -> UInt64 { UInt64(options.removeFirst()) }
    func bool() -> Bool { options.removeFirst() != 0 }
    func int32(_ minusOne: Bool) -> Int32 { Int32(options.removeFirst()) - (minusOne ? 1 : 0) }
    func table() -> [UInt64] { (0..<4).map { _ in UInt64(options.removeFirst()) } }
}
