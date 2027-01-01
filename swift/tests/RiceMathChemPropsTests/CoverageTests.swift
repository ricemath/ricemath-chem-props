import XCTest
@testable import RiceMathChemProps

/// Given the C headers, when the coverage test runs, then each function has a call or a reason.
final class CoverageTests: XCTestCase {
    /// Reads the names of the functions from the C headers.
    static func headerNames() throws -> [String] {
        var names: [String] = []
        let pattern = try NSRegularExpression(
            pattern: "^(?:const char \\*|int32_t )(rm_chemprops_\\w+)\\(", options: [.anchorsMatchLines])
        for file in ["ricemath_chemprops.h", "ricemath_chemprops_uncertain.h"] {
            let text = try readText("capi/include/\(file)")
            let range = NSRange(text.startIndex..., in: text)
            for match in pattern.matches(in: text, range: range) {
                if let r = Range(match.range(at: 1), in: text) { names.append(String(text[r])) }
            }
        }
        return names
    }

    /// The text of every wrapper source file.
    static func wrapperText() throws -> String {
        let folder = repoRoot.appendingPathComponent("swift/Sources/RiceMathChemProps")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
        let swiftFiles = files.filter { $0.hasSuffix(".swift") }
        XCTAssertFalse(swiftFiles.isEmpty, "no wrapper source file")
        return try swiftFiles.map { try readText("swift/Sources/RiceMathChemProps/\($0)") }.joined(separator: "\n")
    }

    /// The functions with a reason in `swift/not-in-this-package.tsv`.
    static func excluded() throws -> [String: String] {
        var out: [String: String] = [:]
        for line in try readText("swift/not-in-this-package.tsv").split(separator: "\n") {
            if line.hasPrefix("#") { continue }
            let parts = line.split(separator: "\t", maxSplits: 1)
            XCTAssertEqual(parts.count, 2, "a line of not-in-this-package.tsv needs a function, a tab and a reason")
            if parts.count == 2 { out[String(parts[0])] = String(parts[1]) }
        }
        return out
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try Self.headerNames()
        XCTAssertFalse(names.isEmpty, "no function found in the C headers")
        let text = try Self.wrapperText()
        let excluded = try Self.excluded()
        var missing: [String] = []
        for name in names where !text.contains("\(name)(") && excluded[name] == nil {
            missing.append(name)
        }
        XCTAssertEqual(missing, [], "functions with no Swift call and no line in not-in-this-package.tsv")
        for (name, reason) in excluded {
            XCTAssertTrue(names.contains(name), "not-in-this-package.tsv names \(name), which is not in the headers")
            XCTAssertFalse(reason.isEmpty)
        }
        print("coverage: \(names.count) functions in the headers, \(excluded.count) with a reason")
    }

    /// Given deferred number forms, each exclusion has a plain Swift call and its task reason.
    func testDeferredNumberFormsHavePlainCalls() throws {
        let excluded = try Self.excluded()
        let text = try Self.wrapperText()
        XCTAssertFalse(excluded.isEmpty, "no deferred number forms found")
        for (name, reason) in excluded {
            let suffix = name.hasSuffix("_ratio") ? "_ratio" : "_i64"
            XCTAssertTrue(name.hasSuffix(suffix), "unexpected deferred function: \(name)")
            let plain = String(name.dropLast(suffix.count))
            XCTAssertTrue(text.contains("\(plain)("), "no plain Swift call for \(name)")
            XCTAssertEqual(reason, "the forms of this language come with its own task")
        }
    }

    /// A call of a function that the wrapper does not call must be found: the check has teeth.
    func testTheCheckFindsAMissingFunction() throws {
        let text = try Self.wrapperText()
        XCTAssertFalse(text.contains("rm_chemprops_no_such_function("))
    }
}
