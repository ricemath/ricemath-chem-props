import Dispatch
import Foundation
import XCTest
@testable import RiceMathChemProps

/// Collects the number of wrong results of four threads.
final class Wrong: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0

    func add() {
        lock.lock()
        count += 1
        lock.unlock()
    }

    var value: Int {
        lock.lock()
        defer { lock.unlock() }
        return count
    }
}

/// Given 4 threads, when they call the library, then each result equals the serial result.
final class ThreadTests: XCTestCase {
    private static func one(_ i: Int) throws -> Double {
        let t = 250.0 + Double(i % 100)
        let a = try antoinePressure(4.5, 1500.0, -60.0, t)
        let b = try dippr100([1.0, 0.5, 0.25, 0.125, 0.0625], t)
        let c = try nasa7CpR([3.5, 0.001, 0.0, 0.0, 0.0, 0.0, 0.0], t)
        let d = try jobackViscosity(30.0, [500.0, -2.0], t)
        do {
            _ = try antoinePressure(Double.nan, 1.0, 1.0, t)
            return Double.nan
        } catch let error as ChempropsError {
            return error.field == "a" ? a + b + c + d : Double.nan
        }
    }

    func testFourThreadsAgreeWithTheSerialRun() throws {
        let n = 400
        let serial = try (0..<n).map { try Self.one($0) }
        let wrong = Wrong()
        DispatchQueue.concurrentPerform(iterations: 4) { start in
            for round in 0..<5 {
                for i in 0..<n {
                    let j = (i + start * 37 + round) % n
                    let value = (try? Self.one(j)) ?? Double.nan
                    if value.bitPattern != serial[j].bitPattern { wrong.add() }
                }
            }
        }
        XCTAssertEqual(wrong.value, 0)
    }
}
