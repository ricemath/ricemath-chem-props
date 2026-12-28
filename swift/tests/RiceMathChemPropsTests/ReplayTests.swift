import XCTest
@testable import RiceMathChemProps

/// Given the replay data of the Java tests, when each row is replayed, then it agrees.
final class ReplayTests: XCTestCase {
    private func records() throws -> [String: String] {
        var out: [String: String] = [:]
        for line in try readText("tests/fixtures/records.tsv").split(separator: "\n") {
            if line.hasPrefix("#") || line.hasPrefix("record\t") { continue }
            if let tab = line.firstIndex(of: "\t") {
                out[String(line[..<tab])] = String(line[line.index(after: tab)...])
            }
        }
        return out
    }

    private func cases() throws -> [String: [String: String]] {
        var out: [String: [String: String]] = [:]
        for row in try readTable("tests/fixtures/cases.tsv", header: true) {
            out[row[0], default: [:]][row[1]] = row[2]
        }
        return out
    }

    private func run(_ row: [String], single: Bool, _ fixtures: (records: [String: String], cases: [String: [String: String]]),
                     _ table: [String: ReplayFunction]) throws -> [Double] {
        let key = row[0]
        let named = fixtures.cases[row[1]] ?? [:]
        let t = number(row[2])
        let extra = numberList(row[3])
        if key == "parse_record" || key == "record_eval" {
            let line = try XCTUnwrap(fixtures.records[try XCTUnwrap(named["record"])])
            let parsed = single ? try parseRecordF32(line) : try parseRecord(line)
            let record = try XCTUnwrap(parsed)
            if key == "parse_record" { return [record.tmin, record.tmax] + record.coefficients }
            return [single ? Double(try recordEval(record, Float(t))) : try recordEval(record, t)]
        }
        let call = try XCTUnwrap(table[key], "no replay function for \(key)")
        let box = Counter()
        let args = ReplayArgs(
            scalar: { name in
                if name == "t" { return t }
                if let text = named[name] { return numberList(text).first ?? Double.nan }
                defer { box.value += 1 }
                return box.value < extra.count ? extra[box.value] : Double.nan
            },
            array: { name in numberList(named[name]) })
        return [try call(args)]
    }

    private func replay(_ file: String, single: Bool) throws -> (rows: Int, errors: Int) {
        let fixtures = (records: try records(), cases: try cases())
        let table = single ? replayTableFloat() : replayTableDouble()
        let eps = single ? pow(2.0, -23.0) : pow(2.0, -52.0)
        var rows = 0
        var errorRows = 0
        for row in try readTable("tests/fixtures/\(file)", header: true) {
            rows += 1
            let at = "\(file) \(row[0]) case \(row[1]) t \(row[2]) x \(row[3]) i \(row[4])"
            if row[5] != "-" {
                errorRows += 1
                do {
                    _ = try run(row, single: single, fixtures, table)
                    XCTFail("\(at): expected error \(row[5]), got a value")
                } catch let error as ChempropsError {
                    if row[5].hasPrefix("InvalidInput:") {
                        XCTAssertEqual(error.kind, .invalidInput, at)
                        XCTAssertEqual(error.field, String(row[5].dropFirst("InvalidInput:".count)), at)
                    } else {
                        XCTAssertEqual(error.kind, .noValue, at)
                    }
                }
                continue
            }
            let values = try run(row, single: single, fixtures, table)
            let index = row[4] == "-" ? 0 : Int(row[4]) ?? 0
            let want = number(row[6])
            let bound = number(row[8]) * eps * number(row[7])
            XCTAssertTrue(abs(values[index] - want) <= bound, "\(at): got \(values[index]) oracle \(want) bound \(bound)")
        }
        return (rows, errorRows)
    }

    func testReplayDouble() throws {
        let counts = try replay("values.tsv", single: false)
        XCTAssertGreaterThan(counts.rows, 1000)
        XCTAssertGreaterThan(counts.errors, 0)
        print("replay f64 rows \(counts.rows) error rows \(counts.errors)")
    }

    func testReplayFloat() throws {
        let counts = try replay("values_f32.tsv", single: true)
        XCTAssertGreaterThan(counts.rows, 1000)
        print("replay f32 rows \(counts.rows) error rows \(counts.errors)")
    }

    func testFunctionsWithoutReplayData() throws {
        let have = try fixtureNames()
        let known = Set(replayTableDouble().keys).union(replayTablePropagate().keys)
        XCTAssertFalse(have.isEmpty)
        for name in known.subtracting(have).sorted() {
            print("no replay data: \(name): no row in tests/fixtures/values.tsv or values_f32.tsv")
        }
    }

    /// The inverse functions: the crate finds t within a relative 1e-8 (1e-5 in Float).
    func testInverseAndMixtureReferences() throws {
        var count = 0
        for single in [false, true] {
            let doubles = replayTableDouble()
            let floats = replayTableFloat()
            for file in ["inverse", "mixture"] {
                for row in try readTable("tests/data/\(file).tsv", header: false) {
                    let inverse = file == "inverse"
                    let list = row[1].split(separator: " ").map { number(String($0)) }
                    var scalars: [Double] = []
                    var arrays: [[Double]] = []
                    if inverse {
                        let n = row[0].hasPrefix("wagner") || row[0].hasPrefix("dippr_102")
                            || row[0].hasPrefix("dippr_105") ? 4 : 5
                        arrays = [Array(list.prefix(n))]
                        scalars = Array(list.dropFirst(n)) + row[3...5].map(number)
                    } else if row[0].hasPrefix("kay_") {
                        arrays = [list, row[2].split(separator: " ").map { number(String($0)) }]
                    } else {
                        scalars = row[1...(row[3] == "-" ? 2 : 3)].map(number)
                    }
                    let want = number(row[inverse ? 2 : 4])
                    let box = Counter()
                    let boxArrays = Counter()
                    let args = ReplayArgs(
                        scalar: { _ in defer { box.value += 1 }; return scalars[box.value] },
                        array: { _ in defer { boxArrays.value += 1 }; return arrays[boxArrays.value] })
                    let call = try XCTUnwrap(single ? floats[row[0]] : doubles[row[0]], row[0])
                    let got = try call(args)
                    let eps = single ? pow(2.0, -23.0) : pow(2.0, -52.0)
                    let tolerance = inverse ? (single ? 1e-5 : 1e-8) * want : 4 * eps * max(abs(want), 1e-300)
                    XCTAssertTrue(abs(got - want) <= abs(tolerance), "\(row[0]): got \(got) want \(want)")
                    count += 1
                }
            }
        }
        XCTAssertGreaterThan(count, 100)
        print("inverse and mixture references: \(count) passed")
    }
}

/// A counter that a closure can change.
final class Counter {
    var value = 0
}
