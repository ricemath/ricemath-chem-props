import Foundation
@testable import RiceMathChemProps

/// The root of the repository, found from the place of this file.
let repoRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

func readText(_ relative: String) throws -> String {
    try String(contentsOf: repoRoot.appendingPathComponent(relative), encoding: .utf8)
}

/// Reads a tab table: no comment lines, no empty lines, no header line when `header` is true.
func readTable(_ relative: String, header: Bool) throws -> [[String]] {
    var rows: [[String]] = []
    var first = header
    for line in try readText(relative).split(separator: "\n", omittingEmptySubsequences: false) {
        if line.hasPrefix("#") || line.isEmpty { continue }
        if first {
            first = false
            continue
        }
        rows.append(line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init))
    }
    return rows
}

func number(_ text: String) -> Double {
    switch text {
    case "-", "nan": return Double.nan
    case "inf": return Double.infinity
    case "-inf": return -Double.infinity
    default: return Double(text) ?? Double.nan
    }
}

func numberList(_ text: String?) -> [Double] {
    guard let text, text != "-" else { return [] }
    return text.split(separator: ",").map { number(String($0)) }
}

/// The inputs of one replayed call, read by the name of the C input.
final class ReplayArgs {
    private let scalarFn: (String) -> Double
    private let arrayFn: (String) -> [Double]

    init(scalar: @escaping (String) -> Double, array: @escaping (String) -> [Double]) {
        scalarFn = scalar
        arrayFn = array
    }

    func scalar(_ name: String) -> Double { scalarFn(name) }
    func array(_ name: String) -> [Double] { arrayFn(name) }
}

typealias ReplayFunction = (ReplayArgs) throws -> Double

/// Every function name that has a row in the tables of `tests/fixtures`.
func fixtureNames() throws -> Set<String> {
    var names = Set<String>()
    for file in ["values.tsv", "values_f32.tsv"] {
        for row in try readTable("tests/fixtures/\(file)", header: true) { names.insert(row[0]) }
    }
    return names
}
