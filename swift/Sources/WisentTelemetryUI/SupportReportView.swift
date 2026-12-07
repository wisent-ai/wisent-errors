// Help → Report a Problem in every Wisent app: write to support with the
// installation's facts attached, and read the replies to every report this
// installation filed. It files and reads exactly what `<product> support
// report|status` does (`WisentTelemetry.fileReport`, `reports`).

#if canImport(SwiftUI)
import Foundation
import SwiftUI
import WisentErrors

@available(macOS 13, iOS 16, *)
@MainActor
public final class SupportReports: ObservableObject {
    public let telemetry: WisentTelemetry?
    @Published public var subject = ""
    @Published public var details = ""
    @Published public var email = ""
    @Published public var withFailure = true
    @Published public private(set) var sending = false
    @Published public private(set) var refreshing = false
    @Published public private(set) var filed: String?
    @Published public private(set) var failure: String?
    @Published public private(set) var reports: [[String: Any]] = []

    public init(telemetry: WisentTelemetry?) {
        self.telemetry = telemetry
    }

    public func send() async {
        guard let telemetry, !sending else { return }
        let cleanDetails = details.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !cleanDetails.isEmpty else { return }
        let cleanSubject = subject.trimmingCharacters(in: .whitespacesAndNewlines)
        let cleanEmail = email.trimmingCharacters(in: .whitespacesAndNewlines)
        sending = true
        failure = nil
        filed = nil
        defer { sending = false }
        do {
            let answer = try await telemetry.fileReport(subject: cleanSubject, description: cleanDetails, email: cleanEmail, withFailure: withFailure)
            let reportId: String
            if let id = answer["id"] as? String { reportId = id } else { reportId = "?" }
            filed = "Filed as \(reportId). Replies appear below."
            subject = ""
            details = ""
            await refresh()
        } catch {
            failure = "\(error)"
        }
    }

    public func refresh() async {
        guard let telemetry, !refreshing else { return }
        refreshing = true
        defer { refreshing = false }
        do {
            reports = try await telemetry.reports()
        } catch {
            failure = "\(error)"
        }
    }
}

/// The window's content: the report form and this installation's reports.
@available(macOS 13, iOS 16, *)
public struct SupportReportView: View {
    @StateObject private var model: SupportReports
    private let productName: String

    public init(productName: String, telemetry: WisentTelemetry?) {
        self.productName = productName
        _model = StateObject(wrappedValue: SupportReports(telemetry: telemetry))
    }

    public var body: some View {
        Form {
            if model.telemetry == nil {
                Text("This build of \(productName) declares no product, so it cannot file a report.")
                    .foregroundStyle(.secondary)
            } else {
                Section("Ask \(productName)'s support") {
                    TextField("Subject", text: $model.subject)
                    TextEditor(text: $model.details)
                        .frame(minHeight: 120)
                        .accessibilityLabel("What you were doing and what happened")
                    TextField("Email for the reply (optional)", text: $model.email)
                    Toggle("Attach the last failure \(productName) recorded", isOn: $model.withFailure)
                    Text("Sent with it: \(productName)'s version, this system's version and this installation's id. Without an email, the reply appears here.")
                        .font(.callout)
                        .foregroundStyle(.secondary)
                    Button(model.sending ? "Sending…" : "Send report") { Task { await model.send() } }
                        .disabled(model.sending || model.details.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                    if let filed = model.filed { Text(filed).font(.callout) }
                    if let failure = model.failure {
                        Text(failure).font(.callout).foregroundStyle(.red).textSelection(.enabled)
                    }
                }
                Section("Your reports") {
                    if model.reports.isEmpty {
                        Text("No report filed from this installation yet.").foregroundStyle(.secondary)
                    }
                    ForEach(Array(model.reports.enumerated()), id: \.offset) { _, report in
                        let reportId: String = { if let s = report["id"] as? String { return s }; return "?" }()
                        let reportSubject: String = { if let s = report["subject"] as? String { return s }; return "" }()
                        let heading = "\(reportId) · \(reportSubject)"
                        VStack(alignment: .leading, spacing: 4) {
                            Text(heading).bold()
                            if let unread = report["unread"] as? String {
                                Text(unread).font(.callout).foregroundStyle(.red).textSelection(.enabled)
                            } else {
                                let statusText: String = {
                                    if let s = report["status"] as? String { return s }
                                    return "unknown"
                                }()
                                Text("Status: \(statusText)").font(.callout)
                                if let replies = report["replies"] as? [[String: Any]] {
                                    ForEach(Array(replies.enumerated()), id: \.offset) { _, reply in
                                        if let text = reply["text"] as? String {
                                            Text(text).textSelection(.enabled)
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Button(model.refreshing ? "Refreshing…" : "Refresh") { Task { await model.refresh() } }
                        .disabled(model.refreshing)
                }
            }
        }
        .formStyle(.grouped)
        .task { await model.refresh() }
    }
}

#if os(macOS)
/// The Report a Problem window an app adds beside its other scenes.
@available(macOS 13, *)
public struct WisentSupportWindow: Scene {
    public static let id = "wisent-support"
    private let productName: String
    private let telemetry: WisentTelemetry?

    public init(productName: String, telemetry: WisentTelemetry?) {
        self.productName = productName
        self.telemetry = telemetry
    }

    public var body: some Scene {
        Window("Report a Problem", id: Self.id) {
            SupportReportView(productName: productName, telemetry: telemetry)
                .frame(minWidth: 520, minHeight: 560)
        }
    }
}

/// Help → Report a Problem…, opening `WisentSupportWindow`.
@available(macOS 13, *)
public struct WisentReportProblemCommand: View {
    @Environment(\.openWindow) private var openWindow

    public init() {}

    public var body: some View {
        Button("Report a Problem…") { openWindow(id: WisentSupportWindow.id) }
    }
}
#endif
#endif
