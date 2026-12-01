// What the real Echo app collector answers to `wisent-errors-swift telemetry
// flush`: the queue delivered or the collector's refusal kept
// (ReachedDeliveryTests), and the events a collector failing on its side did
// not take (FailingDeliveryTests). The cases they share are DeliveryCase's
// (DeliveryTests.swift).

import Foundation
import XCTest

final class ReachedDeliveryTests: DeliveryCase {
    func test_telemetry_flush_delivers_to_the_real_collector_or_keeps_its_refusal() throws {
        let address = try collector()
        let app = try required("WISENT_TELEMETRY_TEST_APP_ID", "an app the collector's MOBILE_ANALYTICS_APPS_JSON declares")
        let reached = telemetry(["WISENT_TELEMETRY_COLLECTOR_URL": address])

        // A declared app: the failure's own send delivers it, and a flush finds nothing left.
        XCTAssertEqual(try run(["telemetry", "set", "errors"] + product(app), environment: reached).status, 0)
        XCTAssertEqual(try run(failure(app, ["--cause-id", "pairs-unreadable"]), environment: reached), Ran(status: 0, stdout: "", stderr: ""))
        let delivered = try lastDelivery()
        XCTAssertEqual(delivered["sent"] as? Int, 1)
        XCTAssertEqual(delivered["remaining"] as? Int, 0)
        XCTAssertTrue(delivered["stopped"] is NSNull, "\(delivered)")
        XCTAssertEqual(try queuedOnDisk(), [], "the accepted event left the queue")
        let after = try run(["telemetry", "flush"] + product(app), environment: reached)
        XCTAssertEqual(after.status, 0, "\(after)")
        XCTAssertEqual(try flushed(after), ["sent": 0, "remaining": 0, "skipped": NSNull()] as NSDictionary)

        // An app the collector does not declare: its HTTP 403
        // (https://www.rfc-editor.org/rfc/rfc9110.html#section-15.5.4) with its declared cause.
        let undeclared = root.appendingPathComponent("undeclared")
        let elsewhereApp = "wisent-errors-test-undeclared"
        let toUndeclared = telemetry(["WISENT_TELEMETRY_COLLECTOR_URL": address], home: undeclared)
        XCTAssertEqual(try run(["telemetry", "set", "errors"] + product(elsewhereApp), environment: toUndeclared).status, 0)
        let queued = try run(failure(elsewhereApp), environment: toUndeclared)
        let event = try onlyEvent(undeclared)
        let answer = try ask(address, posting: event.body)
        XCTAssertEqual(answer.status, 403, answer.body)
        XCTAssertEqual((try object(Data(answer.body.utf8), answer.body))["cause"] as? String, "app-undeclared", answer.body)
        // The collector's JSON answer, written again compactly with its keys sorted, as the live run said it.
        let echoRefusal = #"{"cause":"app-undeclared","code":"refused","doc":"https://echo.wisent.com/docs/errors#echo-analytics-collect-app-undeclared","error":"POST /api/analytics/mobile/collect: recording an event of mobile app wisent-errors-test-undeclared: no mobile app this deployment declares with a collector answers to wisent-errors-test-undeclared, so an event from it is not stored; observed: the beacon named app wisent-errors-test-undeclared","operation":"echo.analytics.collect","remedy":"send the app id the mobile analytics settings declare, or declare wisent-errors-test-undeclared there with its collector URL and an analytics backend","retryable":false}"#
        let refused = deliver(
            "collector-refused",
            "sending event \(event.id) to \(address): the collector refused HTTP 403: \(echoRefusal); observed: 1 event(s) stay queued",
            fix: "the answer names what the collector refuses and how to fix it; when its cause is app-undeclared, declare app \(elsewhereApp) in the Echo deployment's MOBILE_ANALYTICS_APPS_JSON with its collector URL and an analytics backend; the events are sent again on the next flush")
        XCTAssertEqual(queued, Ran(status: 0, stdout: "", stderr: said(refused.kept)), "the failure's own send says the refusal, and the command goes on")
        let flushed403 = try run(["telemetry", "flush"] + product(elsewhereApp), environment: toUndeclared)
        XCTAssertEqual(flushed403.status, 1, "\(flushed403)")
        XCTAssertEqual(flushed403.stderr, refused.lines)
        XCTAssertEqual(try flushed(flushed403), ["sent": 0, "remaining": 1, "skipped": NSNull()] as NSDictionary)
        XCTAssertEqual(try stopped(undeclared), refused.kept)
        XCTAssertEqual(try queuedOnDisk(undeclared), [event.id], "the refused event still waits")

        // An address that is not a collector: its answer, a page of text ending
        // in a line end, quoted on one line inside the sentence, the event kept.
        let robots = try origin(address, before: "/api/") + "/robots.txt"
        let toRobots = telemetry(["WISENT_TELEMETRY_COLLECTOR_URL": robots], home: undeclared)
        let notCollector = try ask(robots, posting: event.body)
        XCTAssertEqual(notCollector.status, 404, notCollector.body)
        XCTAssertEqual(notCollector.body, "This address serves only Echo's collectors.\n")
        let unreadable = deliver(
            "collector-answer-unreadable",
            "reading the collector's answer to event \(event.id): the answer is not the collector's {\"ok\": true}: \"This address serves only Echo's collectors.\\n\"; observed: HTTP 404 from \(robots)",
            fix: "check that \(robots) is the Echo app collector, /api/analytics/mobile/collect")
        let elsewhere = try run(["telemetry", "flush"] + product(elsewhereApp), environment: toRobots)
        XCTAssertEqual(elsewhere.status, 69, "\(elsewhere)")
        XCTAssertEqual(elsewhere.stderr, unreadable.lines)
        XCTAssertEqual(try stopped(undeclared), unreadable.kept)
        XCTAssertEqual(try queuedOnDisk(undeclared), [event.id], "the event still waits")
    }
}

final class FailingDeliveryTests: DeliveryCase {
    func test_telemetry_flush_keeps_the_events_a_collector_failing_on_its_side_did_not_take() throws {
        let failing = try required(
            "WISENT_TELEMETRY_TEST_FAILING_COLLECTOR",
            "a collector deployment that answers with a server error, such as an Echo that cannot reach its database")
        // The collector checks the app before it writes: only an app it
        // declares reaches the store that fails.
        let app = try required("WISENT_TELEMETRY_TEST_APP_ID", "an app the collector's MOBILE_ANALYTICS_APPS_JSON declares")
        let toFailing = telemetry(["WISENT_TELEMETRY_COLLECTOR_URL": failing])
        XCTAssertEqual(try run(["telemetry", "set", "errors"] + product(app), environment: toFailing).status, 0)
        XCTAssertEqual(try run(failure(app), environment: toFailing).status, 0)
        let event = try onlyEvent()
        // The 5xx server error class: https://www.rfc-editor.org/rfc/rfc9110.html#section-15.6
        let answer = try ask(failing, posting: event.body)
        XCTAssertTrue((500..<600).contains(answer.status), "\(answer.status) \(answer.body)")
        // The deployment's own answer is quoted on one line: written again
        // compactly when it is JSON, else as a JSON string, so read back as
        // JSON it is the answer the collector gave.
        let fix = "nothing on this machine is to fix: the events are sent again on the next flush; a collector that keeps failing is reported with `wisent-errors-test support report`, or from an app's Help → Report a Problem"
        let ran = try run(["telemetry", "flush"] + product(app), environment: toFailing)
        XCTAssertEqual(ran.status, 69, "\(ran)")
        let lines = ran.stderr.components(separatedBy: "\n")
        XCTAssertEqual(lines.count, 4, "three lines, the answer inside the first: \(ran.stderr)")
        let prefix = "Error: sending event \(event.id) to \(failing): the collector failed on its own side, HTTP \(answer.status): "
        let suffix = "; observed: 1 event(s) stay queued"
        let first = try XCTUnwrap(lines.first)
        XCTAssertTrue(first.hasPrefix(prefix) && first.hasSuffix(suffix), first)
        let quoted = Data(first.dropFirst(prefix.count).dropLast(suffix.count).utf8)
        let given: NSObject
        do {
            given = try XCTUnwrap(try JSONSerialization.jsonObject(with: Data(answer.body.utf8), options: [.fragmentsAllowed]) as? NSObject)
        } catch {
            // discarded: an answer that is not JSON is quoted as the text it is, which is what the line is compared with.
            given = answer.body as NSString
        }
        XCTAssertEqual(try JSONSerialization.jsonObject(with: quoted, options: [.fragmentsAllowed]) as? NSObject, given, first)
        XCTAssertEqual(Array(lines.dropFirst()), ["fix: \(fix)", "cause: wisent-errors.telemetry.deliver.collector-failed; https://github.com/wisent-ai/wisent-errors/blob/main/docs/errors/telemetry.md#wisent-errors-telemetry-deliver-collector-failed", ""])
        XCTAssertEqual(try flushed(ran), ["sent": 0, "remaining": 1, "skipped": NSNull()] as NSDictionary)
        XCTAssertEqual(try stopped(), "\(first.dropFirst("Error: ".count)); fix: \(fix)")
        XCTAssertEqual(try queuedOnDisk(), [event.id], "the event still waits")
    }
}
#endif
