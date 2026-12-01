// Delivering what telemetry queued: the queue sent to the collector oldest
// first, each event dropped once the collector accepts it, and the outcome
// kept in `delivery.json` (docs/telemetry.md).

import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif

extension WisentTelemetry {
    /// Send the queue on a detached task; `settled` runs when the attempt ends.
    public func flushInBackground(settled: @escaping @Sendable () -> Void = {}) {
        Task.detached(priority: .utility) { [self] in
            if let stopped = await self.flush().stopped { Self.say(stopped) }
            settled()
        }
    }

    /// What one flush did: how many went, how many wait, and why it stopped.
    public struct Delivered: Sendable {
        public let sent: Int
        public let remaining: Int
        /// Why it stopped, as one sentence: `refusal`'s, or `TelemetryError.noHome`'s.
        public let stopped: String?
        public let skipped: String?
        /// The declared refusal that stopped it, when one did.
        public let refusal: DeclaredRefusal?

        init(sent: Int, remaining: Int, skipped: String? = nil) {
            (self.sent, self.remaining, self.stopped, self.skipped, self.refusal) = (sent, remaining, nil, skipped, nil)
        }

        /// Stopped by what a reader or writer of the store threw: a `TelemetryError`.
        init(sent: Int, remaining: Int, stoppedBy error: Error) {
            (self.sent, self.remaining, self.stopped, self.skipped) = (sent, remaining, "\(error)", nil)
            self.refusal = (error as? TelemetryError)?.refusal
        }

        init(sent: Int, remaining: Int, refused refusal: DeclaredRefusal) {
            (self.sent, self.remaining, self.stopped, self.skipped, self.refusal) = (sent, remaining, refusal.description, nil, refusal)
        }
    }

    /// Send every queued event oldest first, dropping each the collector
    /// accepted; the first refusal or transport error stops it, and the
    /// outcome is kept in `delivery.json`.
    public func flush() async -> Delivered {
        let events: [[String: Any]]
        do { events = try queued() } catch { return Delivered(sent: 0, remaining: 0, stoppedBy: error) }
        if Self.doNotTrack { return Delivered(sent: 0, remaining: events.count, skipped: "DO_NOT_TRACK") }
        // A consent file telemetry did not write sends nothing, and the
        // flush says why instead of reading it as unanswered.
        let chosen: TelemetryLevel?
        do {
            chosen = try level()
        } catch {
            let delivered = Delivered(sent: 0, remaining: events.count, stoppedBy: error)
            keep(delivered)
            return delivered
        }
        switch chosen {
        case nil: return Delivered(sent: 0, remaining: events.count, skipped: "unanswered")
        case .off?: return Delivered(sent: 0, remaining: events.count, skipped: "off")
        default: break
        }
        let target: URL
        do {
            target = try collector().url
        } catch {
            let delivered = Delivered(sent: 0, remaining: events.count, stoppedBy: error)
            keep(delivered)
            return delivered
        }
        var sent = 0
        var stopped: Delivered?
        for (index, event) in events.enumerated() {
            // fallback: an event without an id is sent and named as "", and its file is never found to remove.
            let eventID = event["eventId"] as? String ?? ""
            let waiting = events.count - index
            let values = [
                "event": eventID, "collector": target.absoluteString, "queued": String(waiting),
                "app": product.appID, "product": product.id, "accepted": "{\"ok\": true}",
            ]
            let refused = { (cause: Cause, answer: [String: String]) in
                Delivered(sent: sent, remaining: events.count - sent, refused: OwnFailures.telemetryDeliver.refusal(cause, values.merging(answer) { $1 }))
            }
            switch await post(event, to: target) {
            case .accepted:
                sent += 1
                guard let path = file("queue")?.appendingPathComponent("\(eventID).json") else { continue }
                do {
                    try remove(path, what: "the sent event \(eventID)")
                    continue
                } catch {
                    stopped = Delivered(sent: sent, remaining: events.count - sent, stoppedBy: error)
                }
            case .refused(let status, let answer):
                stopped = refused(OwnFailures.telemetryDeliverCollectorRefused, ["status": String(status), "answer": Self.oneLine(answer)])
            case .failed(let status, let answer):
                stopped = refused(OwnFailures.telemetryDeliverCollectorFailed, ["status": String(status), "answer": Self.oneLine(answer)])
            case .notCollector(let status, let answer):
                stopped = refused(OwnFailures.telemetryDeliverCollectorAnswerUnreadable, ["status": String(status), "answer": Self.oneLine(answer)])
            case .unreachable(let cause):
                stopped = refused(OwnFailures.telemetryDeliverCollectorUnreachable, ["why": cause])
            }
            break
        }
        // fallback: no stop means every event went.
        let delivered = stopped ?? Delivered(sent: sent, remaining: events.count - sent)
        keep(delivered)
        return delivered
    }

    /// An answer a refusal quotes, on one line, so the refusal stays one
    /// sentence, as Rust's `store::one_line` says it: JSON written again
    /// compactly with its keys sorted, anything else, such as a page of text,
    /// quoted as a JSON string with its line ends escaped.
    static func oneLine(_ answer: String) -> String {
        do {
            let document = try JSONSerialization.jsonObject(with: Data(answer.utf8), options: [.fragmentsAllowed])
            let compact = try JSONSerialization.data(withJSONObject: document, options: [.fragmentsAllowed, .sortedKeys, .withoutEscapingSlashes])
            return String(decoding: compact, as: UTF8.self)
        } catch {
            // discarded: an answer that is not JSON is quoted as the text it is, which is what the refusal shows.
            return jsonQuote(answer)
        }
    }

    /// `object`, an answer already read as JSON, on one line the same way.
    static func oneLine(_ object: [String: Any]) -> String {
        do {
            return String(decoding: try JSONSerialization.data(withJSONObject: object, options: [.sortedKeys, .withoutEscapingSlashes]), as: UTF8.self)
        } catch {
            // discarded: an object JSON cannot write is quoted as Swift describes it, still on one line.
            return jsonQuote("\(object)")
        }
    }

    private enum Answer {
        case accepted
        case refused(Int, String)
        case failed(Int, String)
        case notCollector(Int, String)
        case unreachable(String)
    }

    private func post(_ event: [String: Any], to url: URL) async -> Answer {
        var request = URLRequest(url: url)
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.httpBody = try? JSONSerialization.data(withJSONObject: event)
        let session = self.session
        return await withCheckedContinuation { (answered: CheckedContinuation<Answer, Never>) in
            session.dataTask(with: request) { data, response, error in
                if let error { return answered.resume(returning: .unreachable(error.explained)) }
                let status = (response as? HTTPURLResponse)?.statusCode ?? 0
                let body = data.map { String(decoding: $0, as: UTF8.self) } ?? ""
                let object = data.flatMap { try? JSONSerialization.jsonObject(with: $0) } as? [String: Any]
                if (200..<300).contains(status), object?["ok"] as? Bool == true { // the 2xx Successful class: https://www.rfc-editor.org/rfc/rfc9110#section-15.3
                    return answered.resume(returning: .accepted)
                }
                // A server error is the collector's own failure, whatever its
                // body; below that, the collector refuses with a JSON object.
                if status >= 500 { // the 5xx Server Error class: https://www.rfc-editor.org/rfc/rfc9110#section-15.6
                    return answered.resume(returning: .failed(status, body))
                }
                if !(200..<300).contains(status), object != nil { // https://www.rfc-editor.org/rfc/rfc9110#section-15.3
                    return answered.resume(returning: .refused(status, body))
                }
                answered.resume(returning: .notCollector(status, body))
            }.resume()
        }
    }

    private func keep(_ delivered: Delivered) {
        guard let path = file("delivery.json") else { return }
        let record: [String: Any] = [
            "at": Self.localNow(),
            "sent": delivered.sent,
            "remaining": delivered.remaining,
            "stopped": delivered.stopped.map { ["detail": $0] } as Any? ?? NSNull(),
            "skipped": delivered.skipped as Any? ?? NSNull(),
        ]
        do { try writeObject(record, to: path, what: "the last delivery") } catch { Self.say(error) }
    }
}
