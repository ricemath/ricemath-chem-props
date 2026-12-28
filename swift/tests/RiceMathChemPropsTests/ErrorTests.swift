import XCTest
@testable import RiceMathChemProps

/// Given a bad input, when a function runs, then it throws an error that names the input.
final class ErrorTests: XCTestCase {
    func testInvalidInputNamesTheField() {
        XCTAssertThrowsError(try antoinePressure(Double.nan, 1.0, 1.0, 300.0)) { error in
            let e = error as? ChempropsError
            XCTAssertEqual(e?.kind, .invalidInput)
            XCTAssertEqual(e?.field, "a")
            XCTAssertEqual(e?.position, 0)
            XCTAssertFalse(e?.reason.isEmpty ?? true)
        }
    }

    func testFloatFormThrowsToo() {
        XCTAssertThrowsError(try antoinePressure(Float(4), Float(1200), Float(-50), Float.nan)) { error in
            XCTAssertEqual((error as? ChempropsError)?.field, "t")
            XCTAssertEqual((error as? ChempropsError)?.position, 3)
        }
    }

    func testWrongArrayLengthIsInvalidInput() {
        XCTAssertThrowsError(try dippr100([1.0, 2.0], 300.0)) { error in
            XCTAssertEqual((error as? ChempropsError)?.kind, .invalidInput)
            XCTAssertEqual((error as? ChempropsError)?.field, "c")
        }
    }

    func testGoodCallsAndSmallFunctions() throws {
        let good = try antoinePressure(4.0, 1200.0, -50.0, 300.0)
        XCTAssertEqual(good, 0.15848931924611134, accuracy: 1e-12)
        XCTAssertFalse(chempropsVersion().isEmpty)
        XCTAssertEqual(errorKind(1 + 256), 1)
        XCTAssertEqual(errorKindName(1), "invalid_input")
        XCTAssertFalse(noteText(1).isEmpty)
        XCTAssertFalse(try isInchikey("not a key"))
        XCTAssertFalse(try isInchikeyF32("not a key"))
        XCTAssertNil(try parseRecord(""))
        XCTAssertNil(try parseRecordF32("# comment"))
    }

    func testEmptySliceDoesNotCrash() {
        // A group sum with no group is either a value or an error, never a crash.
        _ = try? groupSum([Double](), [Double]())
        _ = try? groupSum([Float](), [Float]())
    }

    func testUncertainResultHasANote() throws {
        let m = Measured(1.2, stdDev: 0.5)
        let result = try cgTc(m)
        XCTAssertEqual(result.noteKind, 1)
        XCTAssertNotNil(result.noteText)
        XCTAssertEqual(result.notePosition, 0)
        let plain = try cgTc(Measured(5.0, stdDev: 0.0))
        XCTAssertEqual(plain.note, 0)
        XCTAssertNil(plain.noteText)
    }

    func testPropagateWithCorrelation() throws {
        let x = [400.0, 0.3]
        let u = [2.0, 0.02]
        let a = try jobackTcPropagate(x, u)
        let b = try jobackTcPropagate(x, u, r: [1, 0, 0, 1])
        XCTAssertEqual(a.result.value, b.result.value)
        XCTAssertEqual(a.result.stdDev, b.result.stdDev)
        XCTAssertEqual(a.gradient.count, 2)
        let independent = (a.gradient[0] * u[0]).magnitude.squareRoot()
        XCTAssertGreaterThan(a.result.stdDev, 0)
        XCTAssertGreaterThan(independent, 0)
        XCTAssertThrowsError(try jobackTcPropagate(x, u, r: [1, 2, 2, 1])) { error in
            XCTAssertEqual((error as? ChempropsError)?.field, "r")
        }
        XCTAssertThrowsError(try jobackTcPropagate(x, u, r: [1, 0])) { error in
            XCTAssertEqual((error as? ChempropsError)?.field, "r")
        }
    }
}
