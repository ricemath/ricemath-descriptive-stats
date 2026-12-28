// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathDescriptiveStats",
    products: [
        .library(name: "RiceMathDescriptiveStats", targets: ["RiceMathDescriptiveStats"]),
        .executable(
            name: "RiceMathDescriptiveStatsExample", targets: ["RiceMathDescriptiveStatsExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathDescriptiveStats", path: "Sources/CRiceMathDescriptiveStats"),
        .target(
            name: "RiceMathDescriptiveStats", dependencies: ["CRiceMathDescriptiveStats"]),
        .executableTarget(
            name: "RiceMathDescriptiveStatsExample",
            dependencies: ["RiceMathDescriptiveStats"]),
        .testTarget(
            name: "RiceMathDescriptiveStatsTests",
            dependencies: ["RiceMathDescriptiveStats"],
            path: "tests/RiceMathDescriptiveStatsTests"),
    ],
    swiftLanguageModes: [.v6]
)
