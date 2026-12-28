import CRiceMathHtConv

/// A result of a plain call: the value and a code for the first input outside the good range.
public struct Estimate: Sendable, Equatable {
    public let value: Double
    /// 0 when all inputs are in range; else a range code (1 `re`, 2 `pr`, 3 `ra`, and so on).
    public let outOfRange: Int32
}

/// A single precision result of a plain call.
public struct EstimateFloat: Sendable, Equatable {
    public let value: Float
    public let outOfRange: Int32
}

/// A number with its standard deviation.
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public init(value: Double, stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }
    var cValue: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

/// A single precision number with its standard deviation.
public struct MeasuredFloat: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public init(value: Float, stdDev: Float) {
        self.value = value
        self.stdDev = stdDev
    }
    var cValue: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}

/// The kind of a note on a valid result.
public enum NoteKind: Sendable, Equatable {
    case nearLimit
    case unavailable
    case other(Int32)
}

/// A warning on a valid result. The result is valid; read the note.
public struct Note: Sendable, Equatable {
    public let raw: Int32
    public let kind: NoteKind
    /// The zero-based position of the input, or nil when the note names no input.
    public let inputIndex: Int?
    public let text: String

    init?(raw: Int32) {
        if raw == 0 { return nil }
        self.raw = raw
        let code = raw & 255
        switch code {
        case 1: kind = .nearLimit
        case 2: kind = .unavailable
        default: kind = .other(code)
        }
        let position = Int(raw >> 8)
        inputIndex = position > 0 ? position - 1 : nil
        text = noteText(raw)
    }
}

/// A result with a standard deviation and an optional note.
public struct MeasuredResult: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    public let note: Note?
}

/// A single precision result with a standard deviation and an optional note.
public struct MeasuredResultFloat: Sendable, Equatable {
    public let value: Float
    public let stdDev: Float
    public let note: Note?
}

/// A result of an array call: value, standard deviation, note and the gradient of each input.
public struct Propagation: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    public let note: Note?
    public let gradient: [Double]
}

/// A single precision result of an array call.
public struct PropagationFloat: Sendable, Equatable {
    public let value: Float
    public let stdDev: Float
    public let note: Note?
    public let gradient: [Float]
}
