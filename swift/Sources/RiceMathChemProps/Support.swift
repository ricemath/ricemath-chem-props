import CRiceMathChemProps

/// The kind of a failure of the C library.
public enum ChempropsErrorKind: Int32, Sendable {
    /// An input is not valid.
    case invalidInput = 1
    /// The inputs are valid, but the result does not exist.
    case noValue = 2
    /// A required pointer was null.
    case nullPointer = 3
    /// The library caught an internal panic.
    case panic = 4
    /// The library gave a kind that this package does not know.
    case unknownError = 5
}

/// The error that a function throws when the C library rejects a call.
public struct ChempropsError: Error, Sendable, CustomStringConvertible {
    /// The kind of the failure.
    public let kind: ChempropsErrorKind
    /// The name of the input that failed (empty when the library gives none).
    public let field: String
    /// A short text that tells why the call failed.
    public let reason: String
    /// The position of the input, counted from 0, or nil.
    public let position: Int?
    /// A whole number that the library expected, or nil.
    public let expected: UInt64?
    /// A whole number that the library found, or nil.
    public let found: UInt64?
    /// An index that the library reports, or nil.
    public let index: UInt64?
    /// A real number that the library expected, or nil.
    public let expectedValue: Double?
    /// A real number that the library found, or nil.
    public let foundValue: Double?

    /// The error text.
    public var description: String {
        "\(kind) in \(field.isEmpty ? "the call" : field): \(reason)"
    }

    init(code: Int32, detail: RmChempropsErrorDetail) {
        let raw = rm_chemprops_error_kind(code)
        kind = ChempropsErrorKind(rawValue: raw) ?? .unknownError
        field = cText(detail.field)
        reason = cText(detail.reason)
        let place = Int(code >> 8)
        position = place > 0 ? place - 1 : nil
        expected = detail.set & 1 != 0 ? detail.expected : nil
        found = detail.set & 2 != 0 ? detail.found : nil
        index = detail.set & 4 != 0 ? detail.index : nil
        expectedValue = detail.set & 8 != 0 ? detail.expected_value : nil
        foundValue = detail.set & 16 != 0 ? detail.found_value : nil
    }

    init(invalidInput field: String, reason: String) {
        kind = .invalidInput
        self.field = field
        self.reason = reason
        position = nil
        expected = nil
        found = nil
        index = nil
        expectedValue = nil
        foundValue = nil
    }
}

/// A measured number: a value and its standard deviation.
public struct Measured: Sendable, Equatable {
    /// The value.
    public var value: Double
    /// The standard deviation of the value.
    public var stdDev: Double

    /// Makes a measured number.
    public init(_ value: Double, stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }
}

/// A measured number in `Float`.
public struct MeasuredFloat: Sendable, Equatable {
    /// The value.
    public var value: Float
    /// The standard deviation of the value.
    public var stdDev: Float

    /// Makes a measured number.
    public init(_ value: Float, stdDev: Float) {
        self.value = value
        self.stdDev = stdDev
    }
}

/// Gives the position of the input and the text of a note.
func noteParts(_ note: Int32) -> (kind: Int32, text: String?, position: Int?) {
    if note == 0 {
        return (0, nil, nil)
    }
    let kind = rm_chemprops_error_kind(note)
    let place = Int(note >> 8)
    return (kind, String(cString: rm_chemprops_note_text(kind)), place > 0 ? place - 1 : nil)
}

/// The result of a call with measured inputs.
public struct MeasuredResult: Sendable, Equatable {
    /// The value of the result.
    public let value: Double
    /// The standard deviation of the result.
    public let stdDev: Double
    /// The note code. It is 0 when there is no note.
    public let note: Int32
    /// The kind of the note (0 for none, 1 near a limit, 2 the result is not available).
    public var noteKind: Int32 { noteParts(note).kind }
    /// The text of the note, or nil when there is no note.
    public var noteText: String? { noteParts(note).text }
    /// The position of the input that the note names, counted from 0, or nil.
    public var notePosition: Int? { noteParts(note).position }

    init(_ raw: rm_measured_out) {
        value = raw.value
        stdDev = raw.std_dev
        note = raw.note
    }
}

/// The result of a call with measured inputs, in `Float`.
public struct MeasuredResultFloat: Sendable, Equatable {
    /// The value of the result.
    public let value: Float
    /// The standard deviation of the result.
    public let stdDev: Float
    /// The note code. It is 0 when there is no note.
    public let note: Int32
    /// The kind of the note (0 for none, 1 near a limit, 2 the result is not available).
    public var noteKind: Int32 { noteParts(note).kind }
    /// The text of the note, or nil when there is no note.
    public var noteText: String? { noteParts(note).text }
    /// The position of the input that the note names, counted from 0, or nil.
    public var notePosition: Int? { noteParts(note).position }

    init(_ raw: rm_measured_out_f32) {
        value = raw.value
        stdDev = raw.std_dev
        note = raw.note
    }
}

/// The result of a propagate call: the result and the gradient of the function.
public struct Propagated: Sendable, Equatable {
    /// The value, the standard deviation and the note.
    public let result: MeasuredResult
    /// The partial derivative of the result for each input.
    public let gradient: [Double]
}

/// The result of a propagate call, in `Float`.
public struct PropagatedFloat: Sendable, Equatable {
    /// The value, the standard deviation and the note.
    public let result: MeasuredResultFloat
    /// The partial derivative of the result for each input.
    public let gradient: [Float]
}

/// A numeric record that `parseRecord` reads from a text line.
public struct ChempropsRecord: Sendable, Equatable {
    /// The form number of the record.
    public let form: Int32
    /// The number of coefficients that the line gave.
    public let count: UInt64
    /// The lowest temperature of the record, in K.
    public let tmin: Double
    /// The highest temperature of the record, in K.
    public let tmax: Double
    /// The 8 coefficients of the record.
    public let coefficients: [Double]

    init(_ raw: RmChempropsRecord) {
        form = raw.form
        count = raw.count
        tmin = raw.tmin
        tmax = raw.tmax
        coefficients = withUnsafeBytes(of: raw.coefficients) { Array($0.bindMemory(to: Double.self)) }
    }

    func raw() -> RmChempropsRecord {
        var out = RmChempropsRecord()
        out.present = 1
        out.form = form
        out.count = count
        out.tmin = tmin
        out.tmax = tmax
        withUnsafeMutableBytes(of: &out.coefficients) { bytes in
            for (i, c) in coefficients.prefix(8).enumerated() {
                bytes.storeBytes(of: c, toByteOffset: i * 8, as: Double.self)
            }
        }
        return out
    }
}

func cText<T>(_ chars: T) -> String {
    withUnsafeBytes(of: chars) { bytes in
        String(decoding: bytes.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func check(_ code: Int32, _ detail: RmChempropsErrorDetail) throws {
    if rm_chemprops_error_kind(code) != 0 {
        throw ChempropsError(code: code, detail: detail)
    }
}

func withFixed<T, R>(
    _ array: [T], _ count: Int, _ field: String, _ body: (UnsafePointer<T>) throws -> R
) throws -> R {
    if array.count != count {
        let reason = "the array needs \(count) numbers, not \(array.count)"
        throw ChempropsError(invalidInput: field, reason: reason)
    }
    return try array.withUnsafeBufferPointer { try body($0.baseAddress!) }
}

func withOptional<T, R>(
    _ array: [T]?, _ count: Int, _ field: String, _ body: (UnsafePointer<T>?) throws -> R
) throws -> R {
    guard let array else { return try body(nil) }
    return try withFixed(array, count, field) { try body($0) }
}

func withSlice<T, R>(_ array: [T], _ body: (UnsafePointer<T>) throws -> R) throws -> R {
    if array.isEmpty {
        // The C library needs a pointer that is not null, also for an empty slice.
        let dummy = [array.isEmpty ? (0 as Int8) : 0]
        return try dummy.withUnsafeBufferPointer { raw in
            try raw.baseAddress!.withMemoryRebound(to: T.self, capacity: 0) { try body($0) }
        }
    }
    return try array.withUnsafeBufferPointer { try body($0.baseAddress!) }
}

/// Gives the version text of the C library.
public func chempropsVersion() -> String {
    String(cString: rm_chemprops_version())
}

/// Gives the name of the kind of a numeric status code.
public func errorKindName(_ code: Int32) -> String {
    String(cString: rm_chemprops_error_kind_name(code))
}

/// Gives the text of the kind of a note code.
public func noteText(_ note: Int32) -> String {
    String(cString: rm_chemprops_note_text(note))
}

/// Gives the kind (the low byte) of a numeric status code.
public func errorKind(_ code: Int32) -> Int32 {
    rm_chemprops_error_kind(code)
}

/// Tells if a text has the form of an InChIKey.
public func isInchikey(_ key: String) throws -> Bool {
    var out: Int32 = 0
    var detail = RmChempropsErrorDetail()
    let code = key.withCString { rm_chemprops_is_inchikey($0, key.utf8.count, &out, &detail) }
    try check(code, detail)
    return out != 0
}

/// Calls the `f32` form of `isInchikey`. The answer is the same.
public func isInchikeyF32(_ key: String) throws -> Bool {
    var out: Int32 = 0
    var detail = RmChempropsErrorDetail()
    let code = key.withCString { rm_chemprops_is_inchikey_f32($0, key.utf8.count, &out, &detail) }
    try check(code, detail)
    return out != 0
}

/// Reads one text line into a record. It gives nil for an empty line or a comment line.
public func parseRecord(_ line: String) throws -> ChempropsRecord? {
    var out = RmChempropsRecord()
    var detail = RmChempropsErrorDetail()
    let code = line.withCString { rm_chemprops_parse_record($0, line.utf8.count, &out, &detail) }
    try check(code, detail)
    return out.present == 0 ? nil : ChempropsRecord(out)
}

/// Calls the `f32` form of `parseRecord`. The answer is the same.
public func parseRecordF32(_ line: String) throws -> ChempropsRecord? {
    var out = RmChempropsRecord()
    var detail = RmChempropsErrorDetail()
    let code = line.withCString { rm_chemprops_parse_record_f32($0, line.utf8.count, &out, &detail) }
    try check(code, detail)
    return out.present == 0 ? nil : ChempropsRecord(out)
}
