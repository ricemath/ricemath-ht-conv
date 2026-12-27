import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    /// Names of the functions of the C headers, read when the test runs.
    static func headerFunctions() -> [String] {
        var names: [String] = []
        let pattern = try! NSRegularExpression(
            pattern: #"^(?:const )?\w+(?: \*)? ?(rm_\w+)\("#, options: [.anchorsMatchLines])
        for file in ["ricemath_htconv.h", "ricemath_ht_conv_uncertain.h",
                     "ricemath_ht_conv_uncertain_calls.h"] {
            let url = repoRoot.appendingPathComponent("capi/include/" + file)
            let text = (try? String(contentsOf: url, encoding: .utf8)) ?? ""
            let range = NSRange(text.startIndex..., in: text)
            for match in pattern.matches(in: text, range: range) {
                names.append((text as NSString).substring(with: match.range(at: 1)))
            }
        }
        return names
    }

    /// The text of all wrapper files.
    static func wrapperText() -> String {
        let dir = repoRoot.appendingPathComponent("swift/Sources/RiceMathHtConv")
        let files = (try? FileManager.default.contentsOfDirectory(atPath: dir.path)) ?? []
        return files.filter { $0.hasSuffix(".swift") }.sorted().compactMap {
            try? String(contentsOf: dir.appendingPathComponent($0), encoding: .utf8)
        }.joined(separator: "\n")
    }

    /// The functions with a reason in the file of absent functions.
    static func absentFunctions() -> [String: String] {
        var result: [String: String] = [:]
        for line in readLines("swift/not-in-this-package.tsv") where !line.hasPrefix("#") && !line.isEmpty {
            let cells = line.components(separatedBy: "\t")
            if cells.count == 2, !cells[1].isEmpty { result[cells[0]] = cells[1] }
        }
        return result
    }

    func testEveryHeaderFunctionHasACallOrAReason() {
        let names = Self.headerFunctions()
        XCTAssertFalse(names.isEmpty, "no function found in the headers")
        let text = Self.wrapperText()
        let absent = Self.absentFunctions()
        var missing: [String] = []
        for name in names where !text.contains(name + "(") && absent[name] == nil {
            missing.append(name)
        }
        XCTAssertTrue(missing.isEmpty, "no Swift call and no reason for: \(missing.joined(separator: ", "))")
    }

    func testFileOfAbsentFunctionsNamesOnlyHeaderFunctions() {
        let names = Set(Self.headerFunctions())
        for name in Self.absentFunctions().keys {
            XCTAssertTrue(names.contains(name), "\(name) is not a function of the headers")
        }
    }

    func testReplayTableHasAnEntryForEachPlainPair() {
        let text = Self.wrapperText()
        for name in plainTable.keys {
            XCTAssertTrue(text.contains("rm_htconv_\(name)("), "no wrapper for \(name)")
        }
    }
}
