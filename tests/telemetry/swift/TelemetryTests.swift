// The Swift telemetry against the real Echo app collector named by
// WISENT_TELEMETRY_TEST_COLLECTOR, each case in its own directory under the
// package's build directory, removed when it ends.

import Foundation
import XCTest
@testable import WisentErrors

final class TelemetryTests: XCTestCase {
    private var root: URL!

    override func setUpWithError() throws {
        let build = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent(".build")
            .appendingPathComponent("telemetry-swift-\(UUID().uuidString)")
        root = build
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        // A failure queued at level errors is sent at once; without a named
        // collector it would go to the public one. Port 9 is the IANA discard
        // port, which nothing on a test machine answers, so a case that does
        // not name the real collector sends nowhere.
        setenv("WISENT_TELEMETRY_COLLECTOR_URL", TelemetryCase.nothingListens, 1)
        unsetenv("DO_NOT_TRACK")
    }

    override func tearDownWithError() throws {
        try? FileManager.default.removeItem(at: root)
        unsetenv("WISENT_TELEMETRY_COLLECTOR_URL")
    }

    private func telemetry(app: String) -> WisentTelemetry {
        WisentTelemetry(
            product: TelemetryProduct(id: "wisent-errors-test", appID: app, version: "0.0.0"),
            environment: ["WISENT_TELEMETRY_HOME": root.appendingPathComponent("state").path])
    }

    private func failure() -> Failure {
        Failure.orFallback(failurePoint: "wisent-errors-test.pairs.import", code: .notFound, service: "wisent-errors-test")
            .detail("reading \(NSHomeDirectory())/pairs/calm.json: no such file")
    }

    private func collector() throws -> String {
        guard let collector = ProcessInfo.processInfo.environment["WISENT_TELEMETRY_TEST_COLLECTOR"] else {
            throw XCTSkip("blocked, not passed: set WISENT_TELEMETRY_TEST_COLLECTOR to the Echo app collector")
        }
        return collector
    }

    private func settle(_ telemetry: WisentTelemetry, _ report: Failure) async {
        let done = expectation(description: "the report settled")
        telemetry.failure(report) { done.fulfill() }
        await fulfillment(of: [done])
    }

    func testNothingIsQueuedBeforeTheUserAnswers() async throws {
        let telemetry = telemetry(app: "wisent-errors-test-desktop")
        await settle(telemetry, failure())
        XCTAssertEqual(telemetry.status()["level"] as? String, "unanswered")
        XCTAssertEqual(try telemetry.queued().count, 0)
    }

    func testTheCommandLinesConsentIsTheAppsConsent() async throws {
        let state = root.appendingPathComponent("state")
        try FileManager.default.createDirectory(at: state, withIntermediateDirectories: true)
        try Data(#"{"level":"errors","answered_at":"2000-01-01T00:00:00Z"}"#.utf8)
            .write(to: state.appendingPathComponent("consent.json"))
        let telemetry = telemetry(app: "wisent-errors-test-desktop")
        XCTAssertEqual(try telemetry.level(), .errors)
        await settle(telemetry, failure())
        let queued = try telemetry.queued()
        XCTAssertEqual(queued.count, 1)
        let properties = queued[0]["properties"] as? [String: Any]
        let detail = properties?["detail"] as? String ?? ""
        XCTAssertFalse(detail.contains(NSHomeDirectory()), detail)
        XCTAssertTrue(detail.contains("~/pairs/calm.json"), detail)
        XCTAssertEqual(queued[0]["appId"] as? String, "wisent-errors-test-desktop")
    }

    func testAnAppTheCollectorDoesNotDeclareStaysQueuedWithItsRefusal() async throws {
        setenv("WISENT_TELEMETRY_COLLECTOR_URL", try collector(), 1)
        let telemetry = telemetry(app: "wisent-errors-test-undeclared")
        try telemetry.setLevel(.errors)
        await settle(telemetry, failure())
        let delivered = await telemetry.flush()
        XCTAssertEqual(delivered.sent, 0)
        XCTAssertEqual(delivered.remaining, 1)
        let stopped = try XCTUnwrap(delivered.stopped)
        XCTAssertTrue(stopped.contains("HTTP 403"), stopped)
        XCTAssertTrue(stopped.contains("Unknown mobile analytics app"), stopped)
    }

    func testACollectorFailingOnItsSideKeepsTheEventsWithItsOwnFailure() async throws {
        let environment = ProcessInfo.processInfo.environment
        guard let failing = environment["WISENT_TELEMETRY_TEST_FAILING_COLLECTOR"], let app = environment["WISENT_TELEMETRY_TEST_APP_ID"] else {
            throw XCTSkip("blocked, not passed: set WISENT_TELEMETRY_TEST_FAILING_COLLECTOR to a collector deployment that answers with a server error, such as an Echo that cannot reach its database, and WISENT_TELEMETRY_TEST_APP_ID to an app it declares")
        }
        setenv("WISENT_TELEMETRY_COLLECTOR_URL", failing, 1)
        // The collector checks the app before it writes: only an app it
        // declares reaches the store that fails.
        let telemetry = telemetry(app: app)
        try telemetry.setLevel(.errors)
        await settle(telemetry, failure())
        let delivered = await telemetry.flush()
        XCTAssertEqual(delivered.sent, 0)
        XCTAssertEqual(delivered.remaining, 1)
        let stopped = try XCTUnwrap(delivered.stopped)
        XCTAssertTrue(stopped.contains("the collector failed on its own side, HTTP 5"), stopped)
        XCTAssertFalse(stopped.contains("MOBILE_ANALYTICS_APPS_JSON"), stopped)
        XCTAssertTrue(stopped.contains("Help → Report a Problem"), stopped)
        XCTAssertEqual(try telemetry.queued().count, 1)
    }

    func testTheSameFailureAgainIsARepeatCountedInARow() async throws {
        // The discard port: the flush each failure starts keeps the events.
        setenv("WISENT_TELEMETRY_COLLECTOR_URL", TelemetryCase.nothingListens, 1)
        let telemetry = telemetry(app: "wisent-errors-test-desktop")
        try telemetry.setLevel(.errors)
        await settle(telemetry, failure())
        await settle(telemetry, failure())
        await settle(telemetry, failure())
        let repeats = try telemetry.queued().filter { $0["eventName"] as? String == "frustration.repeat_failure" }
        XCTAssertEqual(repeats.count, 2)
        let counts = Set(repeats.compactMap { ($0["properties"] as? [String: Any])?["consecutive"] as? Int })
        XCTAssertEqual(counts, [2, 3])
        XCTAssertTrue(repeats.allSatisfy { ($0["properties"] as? [String: Any])?["failure_point"] as? String == "wisent-errors-test.pairs.import" })
    }

    func testTurningOffDropsWhatWaits() async throws {
        let telemetry = telemetry(app: "wisent-errors-test-desktop")
        try telemetry.setLevel(.errors)
        await settle(telemetry, failure())
        try telemetry.setLevel(.off)
        XCTAssertEqual(try telemetry.queued().count, 0)
    }

    func testAPlainHttpCollectorIsRefusedByName() throws {
        setenv("WISENT_TELEMETRY_COLLECTOR_URL", "http://collector.example/api/analytics/mobile/collect", 1)
        let telemetry = telemetry(app: "wisent-errors-test-desktop")
        XCTAssertThrowsError(try telemetry.collector()) { error in
            XCTAssertTrue("\(error)".contains("WISENT_TELEMETRY_COLLECTOR_URL holds http://collector.example"), "\(error)")
        }
    }

    func testAnUnwritableDirectoryIsNamedAndNothingIsLostSilently() async throws {
        let blocker = root.appendingPathComponent("a-file")
        try Data("not a directory".utf8).write(to: blocker)
        let telemetry = WisentTelemetry(
            product: TelemetryProduct(id: "wisent-errors-test", appID: "wisent-errors-test-desktop", version: "0.0.0"),
            environment: ["WISENT_TELEMETRY_HOME": blocker.appendingPathComponent("telemetry").path])
        XCTAssertThrowsError(try telemetry.setLevel(.errors)) { error in
            XCTAssertTrue("\(error)".contains("a-file"), "the directory is named: \(error)")
            XCTAssertTrue("\(error)".contains("WISENT_TELEMETRY_HOME"), "the fix names the variable: \(error)")
        }
        await settle(telemetry, failure())
    }

    func testADamagedConsentFileIsRefusedAndNothingIsSent() async throws {
        let state = root.appendingPathComponent("state")
        try FileManager.default.createDirectory(at: state, withIntermediateDirectories: true)
        // Spaced and with a second key, so the file is longer than its object
        // written again compactly: the refusal must name the file's own size.
        let damaged = Data("{ \"level\" : \"sometimes\",\n  \"answered_at\" : \"never\" }\n".utf8)
        try damaged.write(to: state.appendingPathComponent("consent.json"))
        let telemetry = telemetry(app: "wisent-errors-test-desktop")
        XCTAssertThrowsError(try telemetry.level()) { error in
            XCTAssertTrue("\(error)".contains("consent.json"), "\(error)")
            XCTAssertTrue("\(error)".contains("sometimes"), "\(error)")
            XCTAssertTrue("\(error)".contains("the file holds \(damaged.count) bytes"), "\(error)")
        }
        await settle(telemetry, failure())
        XCTAssertEqual(telemetry.status()["queued"] as? Int, 0)
    }

    func testAnUnreachableCollectorKeepsTheEvents() async throws {
        // The discard port, which nothing on a test machine answers.
        setenv("WISENT_TELEMETRY_COLLECTOR_URL", TelemetryCase.nothingListens, 1)
        let telemetry = telemetry(app: "wisent-errors-test-desktop")
        try telemetry.setLevel(.errors)
        await settle(telemetry, failure())
        let delivered = await telemetry.flush()
        XCTAssertEqual(delivered.sent, 0)
        XCTAssertEqual(delivered.remaining, 1)
        let stopped = try XCTUnwrap(delivered.stopped)
        XCTAssertTrue(stopped.contains("localhost:\(TelemetryCase.discardPort)"), stopped)
    }

    func testAnAddressThatIsNotACollectorIsNamed() async throws {
        let real = try collector()
        let origin = try XCTUnwrap(real.range(of: "/api/")).lowerBound
        let elsewhere = String(real[..<origin]) + "/robots.txt"
        setenv("WISENT_TELEMETRY_COLLECTOR_URL", elsewhere, 1)
        let telemetry = telemetry(app: "wisent-errors-test-desktop")
        try telemetry.setLevel(.errors)
        await settle(telemetry, failure())
        let delivered = await telemetry.flush()
        XCTAssertEqual(delivered.remaining, 1)
        let stopped = try XCTUnwrap(delivered.stopped)
        XCTAssertTrue(stopped.contains(elsewhere), stopped)
        XCTAssertTrue(stopped.contains("/api/analytics/mobile/collect"), stopped)
    }
}
