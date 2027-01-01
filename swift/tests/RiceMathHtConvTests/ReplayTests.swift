import Foundation
import RiceMathHtConv
import XCTest

/// Replay of the data that the Java tests replay, with the tolerances of the Java tests.
final class ReplayTests: XCTestCase {
    static let rangeNames = ["in", "re", "pr", "ra", "re_c", "viscosity_ratio", "h_over_l",
                             "st_over_sl", "pe", "gz"]

    /// Print the functions that no data row reached, with the reason.
    func report(_ title: String, _ seen: Set<String>) {
        let rest = plainTable.keys.filter { !seen.contains($0) }.sorted()
        print("replay \(title): no replay data for \(rest.count) functions; reason: the files "
            + "that the Java tests replay have no row for them: \(rest.joined(separator: ", "))")
    }

    func testValuesReplayDoubleAndFloat() throws {
        for single in [false, true] {
            var seen = Set<String>()
            var count = 0
            for line in readLines(single ? "tests/fixtures/values_f32.tsv" : "tests/fixtures/values.tsv") {
                if line.hasPrefix("#") || line.hasPrefix("function") || line.isEmpty { continue }
                let row = line.components(separatedBy: "\t")
                let entry = try XCTUnwrap(plainTable[row[0]], "no wrapper in the table for \(row[0])")
                var numbers: [Double] = []
                for k in 0..<entry.numeric { numbers.append(number(row[2 + k])) }
                var ints: [Int64] = []
                if entry.discrete > 0 {
                    let staggered = row[1].hasPrefix("staggered") || row[1] == "from_fluid"
                        || row[1].hasPrefix("assisting")
                    ints.append(staggered ? 1 : 0)
                    if entry.discrete > 1 { ints.append(Int64(row[1].components(separatedBy: "/")[1]) ?? 0) }
                }
                let call = single ? entry.f32 : entry.f64
                do {
                    let (value, range) = try call(numbers, ints)
                    XCTAssertEqual(row[7], "-", "expected an error for \(line)")
                    let oracle = number(row[8])
                    let tolerance = number(row[11]) * epsilon(single) * number(row[10])
                    XCTAssertLessThanOrEqual(abs(value - oracle), tolerance, "value of \(line)")
                    let names = Self.rangeNames
                    XCTAssertEqual(row[12], Int(range) < names.count ? names[Int(range)] : "other", line)
                    if row[13] != "-" {
                        XCTAssertLessThanOrEqual(
                            abs(value - number(row[13])), tolerance + abs(number(row[13]) - oracle),
                            "route X of \(line)")
                    }
                } catch let error as HtConvError {
                    if row[7] == "NoValue" {
                        XCTAssertEqual(error.kind, .noValue, line)
                    } else {
                        XCTAssertTrue(row[7].hasPrefix("InvalidInput:"), "unexpected error for \(line)")
                        XCTAssertEqual(error.kind, .invalidInput, line)
                        XCTAssertEqual(error.field, String(row[7].dropFirst("InvalidInput:".count)), line)
                    }
                }
                seen.insert(row[0])
                count += 1
            }
            XCTAssertGreaterThan(count, 0, "no row replayed")
            report(single ? "values float" : "values double", seen)
        }
    }

    func testFinReplayDoubleAndFloat() throws {
        for single in [false, true] {
            var count = 0
            for file in ["fin.tsv", "annular_fin.tsv"] {
                let annular = file.hasPrefix("annular")
                for line in readLines("tests/data/fin/" + file) {
                    if line.hasPrefix("#") || line.hasPrefix("function") || line.hasPrefix("inner_mr")
                        || line.isEmpty { continue }
                    let row = line.components(separatedBy: "\t")
                    let name = annular ? "annular_fin_efficiency_convective_tip" : row[0]
                    let entry = try XCTUnwrap(plainTable[name], "no wrapper in the table for \(name)")
                    let shift = annular ? 0 : 1
                    var numbers = (0..<entry.numeric).map { number(row[$0 + shift]) }
                    let call = single ? entry.f32 : entry.f64
                    let actual = try call(numbers, []).0
                    let oracle = number(row[annular ? 3 : 4])
                    let tolerance = annular ? (single ? 4e-6 : 2e-11)
                        : number(row[5]) * epsilon(single)
                    XCTAssertLessThanOrEqual(abs(actual - oracle), tolerance * abs(oracle), line)
                    numbers[0] = -1.0
                    XCTAssertThrowsError(try call(numbers, [])) {
                        XCTAssertEqual(($0 as? HtConvError)?.code, 257, "missing fin error")
                    }
                    count += 1
                }
            }
            XCTAssertGreaterThanOrEqual(count, 110, "incomplete fin replay")
        }
    }

    func testPhaseChangeReplayDoubleAndFloat() throws {
        var picks: [String: [Int]] = [:]
        let eleven = Array(0...10)
        picks["rohsenow_heat_flux"] = eleven
        picks["rohsenow_excess_temperature"] = eleven
        picks["zuber_critical_heat_flux"] = Array(eleven.prefix(9))
        for name in ["nusselt_film_thickness", "nusselt_film_local_coefficient",
                     "nusselt_film_condensation_plate"] { picks[name] = Array(eleven.prefix(10)) }
        picks["condensate_flow_per_width"] = [8, 9, 10, 5]
        picks["film_reynolds_number"] = [8, 2]
        picks["inclined_plate_gravity"] = [7, 8]
        picks["zuber_large_plate_constant"] = []
        for single in [false, true] {
            var count = 0
            for line in readLines("tests/data/phase_change/phase_change.tsv") {
                if line.hasPrefix("#") || line.hasPrefix("function") || line.isEmpty { continue }
                let row = line.components(separatedBy: "\t")
                let pick = try XCTUnwrap(picks[row[0]], "no argument list for \(row[0])")
                let actual: Double
                if row[0] == "zuber_large_plate_constant" {
                    actual = single ? Double(zuberLargePlateConstantF32()) : zuberLargePlateConstant()
                } else {
                    let entry = try XCTUnwrap(plainTable[row[0]], "no wrapper in the table for \(row[0])")
                    let numbers = pick.map { number(row[1 + $0]) }
                    actual = try (single ? entry.f32 : entry.f64)(numbers, []).0
                }
                let oracle = number(row[12])
                let tolerance = number(row[13]) * epsilon(single)
                XCTAssertLessThanOrEqual(abs(actual - oracle), tolerance * abs(oracle), line)
                count += 1
            }
            XCTAssertGreaterThanOrEqual(count, 90, "incomplete phase change replay")
        }
        let entry = try XCTUnwrap(plainTable["rohsenow_heat_flux"])
        let bad = [960.0, 0.5, 0.000244140625, 0.625, 4224.0, 2257000.0, 0.0625, 9.75, 0.015625,
                   1.0, -1.0]
        XCTAssertThrowsError(try entry.f64(bad, [])) {
            XCTAssertEqual(($0 as? HtConvError)?.kind, .invalidInput)
        }
    }

    func testUncertaintyReferenceReplay() throws {
        var rows = 0
        var covered = Set<String>()
        for line in readLines("tests/data/uncertain_reference.tsv").dropFirst(2) where !line.isEmpty {
            let c = line.components(separatedBy: "\t")
            let head = c[0].components(separatedBy: ":")
            let suffix = head.count > 1 ? head[1] : ""
            let code: Int64 = ["staggered", "from_fluid", "assisting"].contains(suffix) ? 1 : 0
            let x = c[1].components(separatedBy: ",").map(number)
            let value = number(c[2])
            let want = c[3].components(separatedBy: ",").map(number)
            let plain = try XCTUnwrap(plainTable[head[0]], "no plain entry for \(head[0])")
            let prop = try XCTUnwrap(propagateTable[head[0]], "no propagate entry for \(head[0])")
            let plainValue = try plain.f64(x, [code, code]).0
            let exact = try prop.f64(x, [Double](repeating: 0, count: x.count), code)
            XCTAssertEqual(exact.0.bitPattern, plainValue.bitPattern, "\(head[0]) bits")
            XCTAssertEqual(exact.1, 0.0, "\(head[0]) exact")
            XCTAssertLessThan(abs(exact.0 / value - 1.0), 1e-9, line)
            XCTAssertEqual(exact.2.count, want.count, "\(head[0]) gradient length")
            for (g, w) in zip(exact.2, want) {
                XCTAssertLessThanOrEqual(abs(g - w), 1e-9 * max(abs(w), 1e-300), line)
            }
            let sd = x.map { $0 * 1e-4 }
            let spread = try prop.f64(x, sd, code)
            var sum = 0.0
            for (w, s) in zip(want, sd) { sum += (w * s) * (w * s) }
            XCTAssertLessThanOrEqual(abs(spread.1 - sum.squareRoot()), 1e-8 * sum.squareRoot(), head[0])
            covered.insert(head[0])
            rows += 1
        }
        XCTAssertGreaterThan(rows, 0, "no row replayed")
        let rest = propagateTable.keys.filter { !covered.contains($0) }.sorted()
        print("replay uncertainty: no replay data for \(rest.count) propagate calls; reason: "
            + "tests/data/uncertain_reference.tsv has no row for them: \(rest.joined(separator: ", "))")
    }
}
