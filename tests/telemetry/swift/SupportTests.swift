// The Swift support client and the Report a Problem window's model against a
// real wisent-customer-support named by WISENT_SUPPORT_TEST_URL (its
// /v1/public/reports). The agent lists tickets and replies with
// WISENT_SUPPORT_TEST_AGENT_TOKEN, the support-agent token the service holds
// under its own grant (SUPPORT_AGENT_TOKEN, whose role carries the `reply`
// capability); the service token is refused a reply (403 Missing capability).

import Foundation
import XCTest
@testable import WisentErrors
@testable import WisentTelemetryUI

final class SupportTests: XCTestCase {
    private var root: URL!

    override func setUpWithError() throws {
        root = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent(".build")
            .appendingPathComponent("support-swift-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        // Port 9, the IANA discard port: the failure a case queues is sent
        // nowhere rather than to the public collector.
        setenv("WISENT_TELEMETRY_COLLECTOR_URL", TelemetryCase.nothingListens, 1)
        unsetenv("WISENT_SUPPORT_URL")
    }

    override func tearDownWithError() throws {
        try? FileManager.default.removeItem(at: root)
        unsetenv("WISENT_SUPPORT_URL")
    }

    private func telemetry() -> WisentTelemetry {
        WisentTelemetry(
            product: TelemetryProduct(id: "wisent-errors-test", appID: "wisent-errors-test-desktop", version: "0.0.0"),
            environment: ["WISENT_TELEMETRY_HOME": root.path])
    }

    private func support() throws -> String {
        guard let url = ProcessInfo.processInfo.environment["WISENT_SUPPORT_TEST_URL"] else {
            throw XCTSkip("blocked, not passed: set WISENT_SUPPORT_TEST_URL to a support service's /v1/public/reports")
        }
        return url
    }

    private func agent(_ path: String) throws -> URLRequest {
        let base = try support()
        let origin = String(base[..<base.range(of: "/v1/")!.lowerBound])
        guard let token = ProcessInfo.processInfo.environment["WISENT_SUPPORT_TEST_AGENT_TOKEN"] else {
            throw XCTSkip("blocked, not passed: set WISENT_SUPPORT_TEST_AGENT_TOKEN to that service's support-agent token (its SUPPORT_AGENT_TOKEN, which carries the reply capability)")
        }
        var request = URLRequest(url: URL(string: origin + path)!)
        request.setValue(token, forHTTPHeaderField: "x-support-token")
        return request
    }

    private func queueFailure(_ telemetry: WisentTelemetry) async throws {
        try telemetry.setLevel(.errors)
        let done = expectation(description: "the failure settled")
        telemetry.failure(
            Failure.orFallback(failurePoint: "wisent-errors-test.pairs.import", code: .notFound, service: "wisent-errors-test")
                .detail("reading \(NSHomeDirectory())/pairs/calm.json: no such file"),
            causeID: "pairs-unreadable"
        ) { done.fulfill() }
        await fulfillment(of: [done])
    }

    @MainActor
    func testTheWindowFilesAReportAndShowsItsReply() async throws {
        setenv("WISENT_SUPPORT_URL", try support(), 1)
        let telemetry = telemetry()
        try await queueFailure(telemetry)
        let model = SupportReports(telemetry: telemetry)
        model.subject = "pairs import fails"
        model.details = "the import stops on a file that opens fine"
        await model.send()
        XCTAssertNil(model.failure)
        let filed = try XCTUnwrap(model.filed)
        let id = try XCTUnwrap(filed.split(separator: " ").dropFirst(2).first.map { String($0.dropLast()) })

        let (listed, _) = try await URLSession.shared.data(for: try agent("/v1/support/tickets"))
        let tickets = try XCTUnwrap(try JSONSerialization.jsonObject(with: listed) as? [[String: Any]])
        let ticket = try XCTUnwrap(tickets.first { $0["public_id"] as? String == id })
        let report = (ticket["metadata"] as? [String: Any])?["installation_report"] as? [String: Any]
        XCTAssertEqual(report?["app"] as? String, "wisent-errors-test-desktop")
        XCTAssertEqual((report?["failure"] as? [String: Any])?["cause_id"] as? String, "pairs-unreadable")
        var reply = try agent("/v1/support/tickets/\(ticket["id"] as? String ?? "")/reply")
        reply.httpMethod = "POST"
        reply.setValue("application/json", forHTTPHeaderField: "Content-Type")
        reply.httpBody = Data(#"{"body_text":"Fixed in the next release."}"#.utf8)
        let (answer, response) = try await URLSession.shared.data(for: reply)
        let status = try XCTUnwrap(response as? HTTPURLResponse).statusCode
        XCTAssertTrue(
            (200..<300).contains(status) /* https://www.rfc-editor.org/rfc/rfc9110.html#section-15.3 */,
            "the agent's reply was refused with \(status): \(String(decoding: answer, as: UTF8.self))")

        await model.refresh()
        let read = try XCTUnwrap(model.reports.first { $0["id"] as? String == id })
        XCTAssertEqual(read["status"] as? String, "waiting_on_customer")
        XCTAssertEqual((read["replies"] as? [[String: Any]])?.first?["text"] as? String, "Fixed in the next release.")
    }

    func testAReportWithoutADescriptionIsRefusedBeforeSending() async throws {
        do {
            _ = try await telemetry().fileReport(subject: nil, description: "  ", email: nil, withFailure: false)
            XCTFail("an empty description is refused")
        } catch {
            XCTAssertTrue("\(error)".contains("the report has no description"), "\(error)")
        }
    }

    func testAPlainHttpSupportAddressIsRefusedByName() throws {
        setenv("WISENT_SUPPORT_URL", "http://support.example/v1/public/reports", 1)
        XCTAssertThrowsError(try telemetry().supportAddress()) { error in
            XCTAssertTrue("\(error)".contains("WISENT_SUPPORT_URL holds http://support.example"), "\(error)")
        }
        unsetenv("WISENT_SUPPORT_URL")
        XCTAssertEqual(try telemetry().supportAddress().url, WisentTelemetry.publicSupport)
    }

    func testAReportSupportRefusesSaysWhyAndKeepsNothing() async throws {
        setenv("WISENT_SUPPORT_URL", try support(), 1)
        let telemetry = telemetry()
        do {
            _ = try await telemetry.fileReport(subject: nil, description: "something failed", email: "not an address", withFailure: false)
            XCTFail("support refuses the email")
        } catch {
            XCTAssertTrue("\(error)".contains("support refused HTTP 400: email \"not an address\" is not an email address"), "\(error)")
            namesTheProduct(error)
        }
        let reports = try await telemetry.reports()
        XCTAssertEqual(reports.count, 0)
    }

    func testAnUnreachableSupportFilesNothing() async throws {
        setenv("WISENT_SUPPORT_URL", "http://localhost:\(TelemetryCase.discardPort)/v1/public/reports", 1)
        let telemetry = telemetry()
        do {
            _ = try await telemetry.fileReport(subject: nil, description: "something failed", email: nil, withFailure: false)
            XCTFail("nothing answers")
        } catch {
            XCTAssertTrue("\(error)".contains("support could not be reached"), "\(error)")
            XCTAssertTrue("\(error)".contains("nothing was filed"), "\(error)")
            namesTheProduct(error)
        }
        let reports = try await telemetry.reports()
        XCTAssertEqual(reports.count, 0)
    }

    /// The fix of a refused or unreachable report names the product's own
    /// `support report`, and no placeholder was left unfilled.
    private func namesTheProduct(_ error: Error) {
        XCTAssertTrue("\(error)".contains("`wisent-errors-test support report`"), "\(error)")
        XCTAssertFalse("\(error)".contains("{product}"), "\(error)")
    }

    func testAnAddressThatIsNotSupportIsNamed() async throws {
        let real = try support()
        let origin = try XCTUnwrap(real.range(of: "/v1/")).lowerBound
        let elsewhere = String(real[..<origin]) + "/robots.txt"
        setenv("WISENT_SUPPORT_URL", elsewhere, 1)
        defer { unsetenv("WISENT_SUPPORT_URL") }
        do {
            _ = try await telemetry().fileReport(subject: nil, description: "something failed", email: nil, withFailure: false)
            XCTFail("the answer is not support's")
        } catch {
            XCTAssertTrue("\(error)".contains(elsewhere), "\(error)")
            XCTAssertTrue("\(error)".contains("/v1/public/reports"), "\(error)")
        }
    }
}
