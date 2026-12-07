import Foundation
import WisentErrors

/// Discovers a fleet service URL through the local Stado resolver
/// (`STADO_RESOLVER_URL/v1/resolve/service/<service>`).
public struct StadoServiceDiscovery: Sendable {
    public struct Resolution: Sendable, Equatable {
        public let gatewayURL: URL
        public let generation: UInt64
        public let service: String

        public init(gatewayURL: URL, generation: UInt64, service: String) {
            self.gatewayURL = gatewayURL
            self.generation = generation
            self.service = service
        }
    }

    public struct Failure: LocalizedError, Sendable {
        public let detail: String
        public var errorDescription: String? { detail }

        public init(detail: String) {
            self.detail = detail
        }
    }

    private struct Payload: Decodable {
        let service: String
        let generation: UInt64
        let gatewayUrl: String
    }

    private struct ErrorEnvelope: Decodable {
        let detail: String?
        let error: String?
        let message: String?
    }

    public let consumer: String
    public let servicePrefix: String
    private let resolverOrigin: String?
    private let session: URLSession

    public init(
        consumer: String,
        servicePrefix: String = "",
        environment: [String: String] = ProcessInfo.processInfo.environment
    ) {
        self.consumer = consumer
        self.servicePrefix = servicePrefix
        self.resolverOrigin = environment["STADO_RESOLVER_URL"]
        let configuration = URLSessionConfiguration.ephemeral
        configuration.timeoutIntervalForRequest = .greatestFiniteMagnitude
        configuration.timeoutIntervalForResource = .greatestFiniteMagnitude
        configuration.urlCache = nil
        self.session = URLSession(configuration: configuration)
    }

    public func resolve(_ service: String) async throws -> Resolution {
        let allowed = CharacterSet.alphanumerics.union(CharacterSet(charactersIn: "-_"))
        guard !service.isEmpty, service.unicodeScalars.allSatisfy(allowed.contains) else {
            throw Failure(detail: "The Stado service name '\(service)' is invalid.")
        }
        guard let resolverOrigin, !resolverOrigin.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
            throw Failure(
                detail: "STADO_RESOLVER_URL is not set, so \(service) cannot be discovered for \(consumer)."
            )
        }
        guard let origin = URL(string: resolverOrigin.trimmingCharacters(in: .whitespacesAndNewlines)),
              let scheme = origin.scheme,
              (scheme == "http" || scheme == "https"),
              origin.host != nil
        else {
            throw Failure(detail: "STADO_RESOLVER_URL '\(resolverOrigin)' is not a valid http(s) origin.")
        }
        var components = URLComponents(url: origin, resolvingAgainstBaseURL: false)
        components?.path = "/v1/resolve/service/\(service)"
        guard let endpoint = components?.url else {
            throw Failure(detail: "The Stado resolver endpoint for \(service) is invalid.")
        }
        var request = URLRequest(url: endpoint)
        request.httpMethod = "GET"
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        request.setValue(consumer, forHTTPHeaderField: "X-Stado-Consumer")

        let data: Data
        let response: URLResponse
        do {
            (data, response) = try await session.data(for: request)
        } catch {
            throw Failure(detail: "GET \(endpoint.absoluteString) failed: \(error.explained)")
        }
        guard let http = response as? HTTPURLResponse else {
            throw Failure(detail: "Stado returned a non-HTTP response for \(service).")
        }
        // RFC 9110 §15.3: 2xx indicates success (https://www.rfc-editor.org/rfc/rfc9110#section-15.3).
        guard (200..<300).contains(http.statusCode) else {
            throw Failure(
                detail: "GET \(endpoint.absoluteString) refused \(service) discovery: \(Self.reason(from: data, status: http.statusCode))"
            )
        }
        let decoder = JSONDecoder()
        decoder.keyDecodingStrategy = .convertFromSnakeCase
        let payload: Payload
        do {
            payload = try decoder.decode(Payload.self, from: data)
        } catch {
            throw Failure(
                detail: "Stado's resolution for \(service) at \(endpoint.absoluteString) does not decode: \(error.explained)"
            )
        }
        let expected = "\(servicePrefix)\(service)"
        guard payload.service == expected else {
            throw Failure(
                detail: "Stado resolved \(payload.service) when asked for \(expected) at \(endpoint.absoluteString)."
            )
        }
        guard let gatewayURL = URL(string: payload.gatewayUrl), gatewayURL.host != nil else {
            throw Failure(
                detail: "Stado returned invalid gateway URL '\(payload.gatewayUrl)' for \(service)."
            )
        }
        return Resolution(gatewayURL: gatewayURL, generation: payload.generation, service: payload.service)
    }

    private static func reason(from data: Data, status: Int) -> String {
        do {
            let decoded = try JSONDecoder().decode(ErrorEnvelope.self, from: data)
            if let detail = decoded.detail, !detail.isEmpty { return "HTTP \(status): \(detail)" }
            if let error = decoded.error, !error.isEmpty { return "HTTP \(status): \(error)" }
            if let message = decoded.message, !message.isEmpty { return "HTTP \(status): \(message)" }
        } catch {
            // Non-JSON error body: fall through to raw UTF-8 text below.
        }
        let body = String(decoding: data, as: UTF8.self).trimmingCharacters(in: .whitespacesAndNewlines)
        return body.isEmpty ? "HTTP \(status)" : "HTTP \(status): \(body)"
    }
}
