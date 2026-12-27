import Foundation
import XCTest

/// The root of the repository, found from the place of this file.
let repoRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

/// Read the lines of a file of the repository. A missing file is a failure.
func readLines(_ path: String, file: StaticString = #filePath, line: UInt = #line) -> [String] {
    let url = repoRoot.appendingPathComponent(path)
    guard let text = try? String(contentsOf: url, encoding: .utf8) else {
        XCTFail("cannot read \(path)", file: file, line: line)
        return []
    }
    return text.split(separator: "\n", omittingEmptySubsequences: false).map(String.init)
}

/// Read a number of a data file; accepts inf and nan.
func number(_ text: String) -> Double {
    switch text {
    case "inf": return Double.infinity
    case "-inf": return -Double.infinity
    case "nan": return Double.nan
    default: return Double(text) ?? Double.nan
    }
}

/// The relative size of one step of a float format.
func epsilon(_ single: Bool) -> Double {
    single ? Double(Float.ulpOfOne) : Double.ulpOfOne
}
