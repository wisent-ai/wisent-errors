import Foundation

/// Names a value an answer, record, or setting leaves out: returns `value`
/// when present, or the explicitly stated `absent` value otherwise.
///
/// Shared across every Wisent Apple app that imports `WisentErrors`, so
/// products do not keep duplicate local copies of `Stated.swift`.
public func stated<Value>(_ value: Value?, absent: Value) -> Value {
    guard let value else { return absent }
    return value
}
