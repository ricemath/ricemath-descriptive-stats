import Foundation

/// The folder of the repository, found from the place of this file.
let repositoryRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

func readText(_ relative: String) throws -> String {
    try String(contentsOf: repositoryRoot.appendingPathComponent(relative), encoding: .utf8)
}

/// The rows of a table file of the fixtures, without comment lines and without the header.
func tableRows(_ relative: String) throws -> [[String]] {
    let lines = try readText(relative).split(separator: "\n", omittingEmptySubsequences: true)
    let rows = lines.filter { !$0.hasPrefix("#") }.map { $0.split(separator: "\t", omittingEmptySubsequences: false).map(String.init) }
    return Array(rows.dropFirst())
}

func number(_ text: String) -> Double {
    switch text.lowercased() {
    case "nan": return Double.nan
    case "inf", "+inf": return Double.infinity
    case "-inf": return -Double.infinity
    default: return Double(text) ?? Double.nan
    }
}
