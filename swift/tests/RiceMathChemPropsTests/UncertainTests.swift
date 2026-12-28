import XCTest
@testable import RiceMathChemProps

/// Given the reference table of the uncertain functions, when each propagate call runs, then it agrees.
final class UncertainTests: XCTestCase {
    func testPropagateAgreesWithTheReference() throws {
        let table = replayTablePropagate()
        var count = 0
        for row in try readTable("tests/data/uncertain_reference.tsv", header: false) {
            guard row[0].hasSuffix("_propagate") else { continue }
            let name = String(row[0].dropLast("_propagate".count))
            guard let call = table[name] else { continue }
            let n = Int(row[1]) ?? 0
            let x = row[2..<(2 + n)].map(number)
            let want = row[(2 + n)...].map(number)
            let got = try call(x)
            XCTAssertEqual(got.count, want.count, name)
            for (g, w) in zip(got, want) {
                XCTAssertTrue(abs(g - w) <= 1e-8 * max(1.0, abs(w)), "\(name): got \(g) want \(w)")
            }
            count += 1
        }
        XCTAssertGreaterThan(count, 10)
        print("uncertain reference rows: \(count)")
    }
}
