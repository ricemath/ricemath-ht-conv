import CRiceMathHtConv

/// The kind of an error.
public enum HtConvErrorKind: Int32, Sendable {
    case invalidInput = 1
    case noValue = 2
    case outOfRange = 3
    case nullPointer = 4
    case panic = 5
    case unknownError = 6
    case badStdDev = 7
    case badCorrelation = 8
    case other = 255
}

/// An error of a call. `kind` tells the cause; `field` and `reason` tell the input.
public struct HtConvError: Error, Sendable, CustomStringConvertible {
    public let kind: HtConvErrorKind
    public let code: Int32
    /// The zero-based position of the input, or nil.
    public let argumentIndex: Int?
    public let field: String
    public let reason: String

    init(code: Int32, detail: rm_htconv_error_detail) {
        self.code = code
        kind = HtConvErrorKind(rawValue: code & 255) ?? .other
        let position = Int(code >> 8)
        argumentIndex = position > 0 ? position - 1 : nil
        var copy = detail
        field = withUnsafeBytes(of: &copy.field) { text($0) }
        reason = withUnsafeBytes(of: &copy.reason) { text($0) }
    }

    init(kind: HtConvErrorKind, field: String, reason: String) {
        self.kind = kind
        code = kind.rawValue
        argumentIndex = nil
        self.field = field
        self.reason = reason
    }

    public var description: String {
        "\(kind): \(field): \(reason)"
    }
}

private func text(_ bytes: UnsafeRawBufferPointer) -> String {
    let end = bytes.firstIndex(of: 0) ?? bytes.count
    return String(decoding: bytes[..<end], as: UTF8.self)
}

/// Check the array lengths of an array call.
func checkShape(inputs: Int, values: Int, stdDevs: Int, correlation: Int?) throws {
    if values != inputs {
        throw HtConvError(kind: .invalidInput, field: "values", reason: "need \(inputs) numbers")
    }
    if stdDevs != inputs {
        throw HtConvError(kind: .invalidInput, field: "stdDevs", reason: "need \(inputs) numbers")
    }
    if let count = correlation, count != inputs * inputs {
        throw HtConvError(kind: .badCorrelation, field: "correlation",
                          reason: "need \(inputs * inputs) numbers, row by row")
    }
}
