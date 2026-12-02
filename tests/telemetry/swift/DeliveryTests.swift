// `wisent-errors-swift telemetry flush` and `telemetry show`, the package's
// command line sending a product's queued telemetry and showing it exactly
// as it will go, as its app's Settings window does (`WisentTelemetry`,
// docs/telemetry.md), run as a process and read back from the queue and
// `delivery.json` on disk: what never reaches a collector
// (UnreachedDeliveryTests: nothing answered yet, a plain-http address
// refused by name, nothing listening, DO_NOT_TRACK, a consent telemetry did
// not write, turning off; and every queue entry `show` cannot read), and
// what the real app collector answers (ReachedDeliveryTests, and
// FailingDeliveryTests for a collector deployment failing on its side) --
// the cases tests/telemetry/delivery/ holds the Rust client to.
//
//   swift test --filter UnreachedDeliveryTests
//   swift test --filter ReachedDeliveryTests
//   swift test --filter FailingDeliveryTests
//
// Rule 4: every `run(...)` below is CommandCase.run
// (tests/swift-cli/CommandCase.swift), which starts the product's own
// binary, wisent-errors-swift -- the executable product Package.swift
// declares, the one a release ships, which `swift test` links beside the
// test bundle (CommandCase.executable) -- as a child process:
// `process.executableURL = Self.executable` (CommandCase.swift:173),
// then `try process.run()` (CommandCase.swift:195).
// Nothing stands in for a collector: UnreachedDeliveryTests sends to the
// discard port on loopback, where nothing listens, so the refusal it reads
// is the real transport's; every case that needs a collector to answer
// sends to the real app collector WISENT_TELEMETRY_TEST_COLLECTOR names
// (and an app its MOBILE_ANALYTICS_APPS_JSON declares,
// WISENT_TELEMETRY_TEST_APP_ID), or to a deployment failing on its side,
// WISENT_TELEMETRY_TEST_FAILING_COLLECTOR, and fails as blocked naming the
// variable when it is not set, never passes.
// Rule 8: the command's environment is cleared and given only HOME,
// CFFIXED_USER_HOME, TMPDIR and XDG_* inside the case's directory under
// .build, and the product's own backend variables, set on each run in the
// case itself: WISENT_TELEMETRY_HOME (the directory the queue and
// `delivery.json` are read back from, inside the case's own),
// WISENT_TELEMETRY_COLLECTOR_URL and DO_NOT_TRACK. They are the only
// backends telemetry has; nothing of the operator's is read or written.
// Rule 9: every sentence, printed outcome, file and exit status of
// UnreachedDeliveryTests was copied from live runs of wisent-errors-swift
// built from this tree (`swift build --product wisent-errors-swift`,
// 2026-11-21): each step run by hand under `env -i` given only HOME,
// CFFIXED_USER_HOME, TMPDIR, XDG_* and the case's WISENT_TELEMETRY_HOME,
// WISENT_TELEMETRY_COLLECTOR_URL and DO_NOT_TRACK inside
// target/probe-swift/delivery*, the queued event chmod 000 and the stray
// and damaged files written byte for byte as here, `delivery.json` and the
// queue read back after each; the transport's and the operating system's
// words are the ones those runs printed. ReachedDeliveryTests was run the
// same way against the collector .wisent-release.json names
// (https://telemetry.wisent.com/api/analytics/mobile/collect): an undeclared
// app's HTTP 403 with cause app-undeclared, said as the collector's JSON
// written again compactly with its keys sorted, and the robots.txt answer
// (HTTP 404, a page of text and a line end), said as one JSON string, were
// said live as the test builds them from the answers it asks for itself. Its first step is
// unprobed: that day the collector answered the declared app
// wisent-telemetry-test HTTP 500 {"error":{"code":"unknown",...}} instead of
// taking the event, and the command said it as collector-failed, the
// sentence FailingDeliveryTests holds. WISENT_TELEMETRY_TEST_FAILING_COLLECTOR
// names no deployment in the gate's environment, so that case was probed
// through that answer and through a loopback node server answering 500 with
// "upstream down\nretry later\n", said live as "upstream down\nretry
// later\n" quoted on the one Error line. A failing deployment's answer is
// its own text, so that case reads the quoted answer back as JSON and
// compares it with what the collector answers this process.

#if os(macOS)
import Foundation
import XCTest

class DeliveryCase: TelemetryCase {
    /// What `telemetry flush` printed: sent, remaining and skipped.
    func flushed(_ ran: Ran) throws -> NSDictionary {
        try XCTUnwrap(try printed(ran) as? NSDictionary, ran.stdout)
    }

    /// The outcome `delivery.json` keeps of the last flush under `home`.
    func lastDelivery(_ home: URL? = nil) throws -> [String: Any] {
        // fallback: the case's own telemetry home unless another is named.
        try object((home ?? state).appendingPathComponent("delivery.json"))
    }

    /// The one line a stopped flush keeps in `delivery.json`.
    func stopped(_ home: URL? = nil) throws -> String? {
        (try lastDelivery(home)["stopped"] as? [String: Any])?["detail"] as? String
    }

    /// The refusal a flush stopped with: its three lines, and the line `delivery.json` keeps.
    func deliver(_ cause: String, _ sentence: String, fix: String) -> (lines: String, kept: String) {
        (refusal("wisent-errors.telemetry.deliver", cause, page: "telemetry", sentence, fix: fix), "\(sentence); fix: \(fix)")
    }
}

final class UnreachedDeliveryTests: DeliveryCase {
    func test_telemetry_flush_keeps_what_no_collector_took_with_why() throws {
        let unreachable = telemetry(["WISENT_TELEMETRY_COLLECTOR_URL": Self.nothingListens])
        let flush = ["telemetry", "flush"] + product()

        // Nothing answered, nothing waiting: nothing is sent and nothing kept.
        let unanswered = try run(flush, environment: unreachable)
        XCTAssertEqual(unanswered.status, 0, "\(unanswered)")
        XCTAssertEqual(unanswered.stderr, "")
        XCTAssertEqual(try flushed(unanswered), ["sent": 0, "remaining": 0, "skipped": "unanswered"] as NSDictionary)
        XCTAssertFalse(FileManager.default.fileExists(atPath: state.path), "a skipped flush keeps nothing")

        XCTAssertEqual(try run(["telemetry", "set", "errors"] + product(), environment: unreachable).status, 0)
        XCTAssertEqual(try run(failure(), environment: unreachable).status, 0)
        let event = try onlyEvent()

        // A plain-http address, refused by name before anything is sent.
        let plainAddress = "http://collector.example.com/api/analytics/mobile/collect"
        let invalid = deliver(
            "collector-invalid",
            "reading the collector address from WISENT_TELEMETRY_COLLECTOR_URL: a collector address must be https://, or http:// on a loopback host; observed: WISENT_TELEMETRY_COLLECTOR_URL holds \(plainAddress)",
            fix: "set WISENT_TELEMETRY_COLLECTOR_URL to the https:// address of the telemetry collector, or unset it")
        let plain = try run(flush, environment: telemetry(["WISENT_TELEMETRY_COLLECTOR_URL": plainAddress]))
        XCTAssertEqual(plain.status, 1, "\(plain)")
        XCTAssertEqual(plain.stderr, invalid.lines)
        XCTAssertEqual(try flushed(plain), ["sent": 0, "remaining": 1, "skipped": NSNull()] as NSDictionary)
        XCTAssertEqual(try stopped(), invalid.kept)
        XCTAssertEqual(try queuedOnDisk(), [event.id], "the event still waits")

        // Nothing listening: the transport's own failure, and the event kept.
        let unreached = deliver(
            "collector-unreachable",
            "sending event \(event.id) to \(Self.nothingListens): the collector could not be reached: \(Self.unconnected); observed: 1 event(s) stay queued",
            fix: "nothing to do: the events are sent on the next flush once the network or the collector is back")
        let nowhere = try run(flush, environment: unreachable)
        XCTAssertEqual(nowhere.status, 69, "\(nowhere)")
        XCTAssertEqual(nowhere.stderr, unreached.lines)
        XCTAssertEqual(try flushed(nowhere), ["sent": 0, "remaining": 1, "skipped": NSNull()] as NSDictionary)
        let kept = try lastDelivery()
        XCTAssertEqual(try stopped(), unreached.kept)
        XCTAssertEqual(kept["sent"] as? Int, 0)
        XCTAssertEqual(kept["remaining"] as? Int, 1)
        XCTAssertEqual(try queuedOnDisk(), [event.id], "the event still waits")
        // When it was tried, as Settings shows it under "Last sent": this
        // host's local time with its offset, never a bare UTC `Z`.
        let at = try XCTUnwrap(kept["at"] as? String)
        let reader = DateFormatter()
        reader.locale = Locale(identifier: "en_US_POSIX")
        reader.dateFormat = "yyyy-MM-dd'T'HH:mm:ss.SSSxxxxx"
        let moment = try XCTUnwrap(reader.date(from: at), "\(at) is RFC 3339 with an offset")
        let offset = TimeZone.current.secondsFromGMT(for: moment)
        XCTAssertEqual(
            String(at.suffix(6)), String(format: "%@%02d:%02d", offset < 0 ? "-" : "+", abs(offset) / 3600, abs(offset) % 3600 / 60),
            "\(at) is in this host's offset")

        // DO_NOT_TRACK: nothing is sent, whatever was answered.
        let untracked = try run(flush, environment: unreachable.merging(["DO_NOT_TRACK": "1"]) { $1 })
        XCTAssertEqual(untracked.status, 0, "\(untracked)")
        XCTAssertEqual(try flushed(untracked), ["sent": 0, "remaining": 1, "skipped": "DO_NOT_TRACK"] as NSDictionary)

        // A consent file telemetry did not write: nothing is sent, and the flush says why.
        let answered = try Data(contentsOf: consent)
        let damaged = Data("{ \"level\" : \"sometimes\" }\n".utf8)
        try damaged.write(to: consent)
        let unread = try run(flush, environment: unreachable)
        let sentence = "reading the telemetry consent from \(consent.path): the file is not what telemetry wrote: level \"sometimes\" is not off, errors or usage; observed: the file holds \(damaged.count) bytes"
        let fix = "answer again, in an app's settings or with `wisent-errors-test telemetry on|off`, which rewrites it, or remove \(consent.path)"
        XCTAssertEqual(unread.status, 1, "\(unread)")
        XCTAssertEqual(unread.stderr, refusal("wisent-errors.telemetry.store", "file-unreadable", page: "telemetry", sentence, fix: fix))
        XCTAssertEqual(try flushed(unread), ["sent": 0, "remaining": 1, "skipped": NSNull()] as NSDictionary)
        XCTAssertEqual(try stopped(), "\(sentence); fix: \(fix)")
        XCTAssertEqual(try Data(contentsOf: consent), damaged, "the damaged file is left as it was")
        try answered.write(to: consent)

        // Turned off: what waited was dropped, and nothing is sent.
        XCTAssertEqual(try run(["telemetry", "set", "off"] + product(), environment: unreachable).status, 0)
        let off = try run(flush, environment: unreachable)
        XCTAssertEqual(off.status, 0, "\(off)")
        XCTAssertEqual(try flushed(off), ["sent": 0, "remaining": 0, "skipped": "off"] as NSDictionary)
        XCTAssertEqual(try queuedOnDisk(), [])
    }

    func test_telemetry_show_prints_the_queue_exactly_as_it_will_go() throws {
        let unreachable = telemetry(["WISENT_TELEMETRY_COLLECTOR_URL": Self.nothingListens])
        let show = ["telemetry", "show"] + product()

        let empty = try run(show, environment: unreachable)
        XCTAssertEqual(empty.status, 0, "\(empty)")
        XCTAssertEqual(try printed(empty) as? NSArray, [] as NSArray)

        XCTAssertEqual(try run(["telemetry", "set", "errors"] + product(), environment: unreachable).status, 0)
        XCTAssertEqual(try run(failure(), environment: unreachable).status, 0)
        let event = try onlyEvent()
        let one = try run(show, environment: unreachable)
        XCTAssertEqual(one.status, 0, "\(one)")
        XCTAssertEqual(one.stderr, "")
        XCTAssertEqual(try printed(one) as? NSArray, [try object(event.body, event.id)] as NSArray, "the event as the queue holds it on disk")

        // A queued event the system refuses to read: no permission for anyone.
        // https://pubs.opengroup.org/onlinepubs/9799919799/utilities/chmod.html
        let file = state.appendingPathComponent("queue").appendingPathComponent("\(event.id).json")
        try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: file.path)
        let refused = try run(show, environment: unreachable)
        try FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: file.path)
        XCTAssertEqual(refused, telemetryRefusal(
            "wisent-errors.telemetry.store", "queued-event-read-refused", status: 1,
            "reading a queued event from \(file.path): the operating system refused the read, so the event it holds was never looked at; observed: \(file.path) is a file of \(event.body.count) bytes; the operating system answered The file “\(event.id).json” couldn’t be opened because you don’t have permission to view it. (NSCocoaErrorDomain 257): The operation couldn’t be completed. Permission denied (NSPOSIXErrorDomain 13)",
            fix: "let the user running wisent-errors-test read it (chmod u+r \(file.path)) so the event is sent; or remove \(file.path), and the event it held is lost, as nothing in wisent-errors-test queues it again"))
        XCTAssertEqual(try Data(contentsOf: file), event.body, "the refused event is left as it was")

        // A queued file telemetry did not write: an object begun and never closed.
        let stray = state.appendingPathComponent("queue").appendingPathComponent("stray.json")
        try Data("{".utf8).write(to: stray)
        XCTAssertEqual(try run(show, environment: unreachable), telemetryRefusal(
            "wisent-errors.telemetry.store", "queued-event-unreadable", status: 1,
            "reading a queued event from \(stray.path): the file is not an event telemetry queued: it is not a JSON object; observed: the file holds 1 bytes",
            fix: "remove \(stray.path): the event it held is lost, as nothing in wisent-errors-test queues it again, and the events beside it are sent as they were"))
        XCTAssertEqual(try text(stray), "{", "the damaged file is left as it was")
        XCTAssertEqual(try queuedOnDisk().sorted(), [event.id, "stray"].sorted(), "the event beside it still waits")
    }
}
#endif
