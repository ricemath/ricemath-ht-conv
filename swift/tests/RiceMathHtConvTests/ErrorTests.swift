import RiceMathHtConv
import XCTest

final class ErrorTests: XCTestCase {
    func testBadInputThrowsWithKindFieldAndReason() {
        XCTAssertThrowsError(try colburnNusselt(re: -1.0, pr: 0.7)) { error in
            guard let error = error as? HtConvError else { return XCTFail("wrong error type") }
            XCTAssertEqual(error.kind, .invalidInput)
            XCTAssertEqual(error.code, 257)
            XCTAssertEqual(error.argumentIndex, 0)
            XCTAssertEqual(error.field, "re")
            XCTAssertEqual(error.reason, "must be finite and greater than 0")
            XCTAssertEqual(error.description, "invalidInput: re: must be finite and greater than 0")
        }
    }

    func testFloatCallThrowsToo() {
        XCTAssertThrowsError(try colburnNusselt(re: Float.nan, pr: 0.7)) { error in
            XCTAssertEqual((error as? HtConvError)?.kind, .invalidInput)
        }
    }

    func testGoodCallHasNoWarning() throws {
        let plain = try colburnNusselt(re: 5e4, pr: 5.0)
        XCTAssertEqual(plain.outOfRange, 0)
        XCTAssertTrue(plain.value.isFinite)
    }

    func testMeasuredCallMatchesPlainValueAndGivesDeviation() throws {
        let plain = try colburnNusselt(re: 5e4, pr: 5.0)
        let result = try colburnNusselt(
            re: Measured(value: 5e4, stdDev: 5.0), pr: Measured(value: 5.0, stdDev: 0.0))
        XCTAssertEqual(result.value.bitPattern, plain.value.bitPattern)
        XCTAssertGreaterThan(result.stdDev, 0)
        XCTAssertNil(result.note)
    }

    func testNoteNearLimitIsRead() throws {
        let result = try colburnNusselt(
            re: Measured(value: 1.0e4, stdDev: 2.0e3), pr: Measured(value: 5.0, stdDev: 0.0))
        let note = try XCTUnwrap(result.note)
        XCTAssertEqual(note.kind, .nearLimit)
        XCTAssertEqual(note.inputIndex, 0)
        XCTAssertFalse(note.text.isEmpty)
    }

    func testBadStandardDeviationAndBadCorrelation() {
        XCTAssertThrowsError(try colburnNusselt(
            re: Measured(value: 5e4, stdDev: -1.0), pr: Measured(value: 5.0, stdDev: 0.0))) {
            XCTAssertEqual(($0 as? HtConvError)?.kind, .badStdDev)
        }
        XCTAssertThrowsError(try colburnNusseltPropagate(
            values: [5e4, 5.0], stdDevs: [1.0, 0.1], correlation: [1.0, 2.0, 2.0, 1.0])) {
            XCTAssertEqual(($0 as? HtConvError)?.kind, .badCorrelation)
        }
        XCTAssertThrowsError(try colburnNusseltPropagate(values: [5e4], stdDevs: [1.0])) {
            XCTAssertEqual(($0 as? HtConvError)?.field, "values")
        }
    }

    func testHelperFunctionsOfTheLibrary() {
        XCTAssertFalse(coreVersion().isEmpty)
        XCTAssertEqual(errorKindName(257), "invalid_input")
        XCTAssertEqual(errorKind(257), 1)
        XCTAssertGreaterThan(zuberLargePlateConstant(), 0)
        XCTAssertGreaterThan(zuberLargePlateConstantF32(), 0)
    }
}
