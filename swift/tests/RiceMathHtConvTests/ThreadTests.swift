import RiceMathHtConv
import XCTest

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheSameValues() async throws {
        let expected = try colburnNusselt(re: 5e4, pr: 5.0).value
        let sums = await withTaskGroup(of: Double.self) { group in
            for _ in 0..<4 {
                group.addTask {
                    var total = 0.0
                    for _ in 0..<2000 {
                        total += (try? colburnNusselt(re: 5e4, pr: 5.0).value) ?? Double.nan
                        _ = try? colburnNusselt(re: -1.0, pr: 0.7)
                    }
                    return total
                }
            }
            var all: [Double] = []
            for await sum in group { all.append(sum) }
            return all
        }
        XCTAssertEqual(sums.count, 4)
        for sum in sums { XCTAssertEqual(sum, expected * 2000, accuracy: 1e-6 * expected * 2000) }
    }
}
