import CryptoKit
import Foundation
import Security
import WisentErrors

/// Acquires scoped workload credentials from a Skarbiec HTTP broker using an
/// Ed25519 workload signing key stored in the system Keychain.
public struct SkarbiecWorkloadClient: Sendable {
    public struct Failure: LocalizedError, Sendable {
        public let detail: String
        public var errorDescription: String? { detail }

        public init(detail: String) {
            self.detail = detail
        }
    }

    private struct IssueRequest: Encodable {
        let id: String
        let field: String
        let workloadId: String
        let workloadTimestamp: UInt64
        let workloadNonce: String
        let workloadSignature: String

        enum CodingKeys: String, CodingKey {
            case id
            case field
            case workloadId = "workload_id"
            case workloadTimestamp = "workload_timestamp"
            case workloadNonce = "workload_nonce"
            case workloadSignature = "workload_signature"
        }
    }

    private struct IssueResponse: Decodable { let token: String }
    private struct ReadResponse: Decodable { let value: String }

    public let consumer: String
    public let workloadID: String
    public let displayName: String
    private let keychainService: String

    public init(consumer: String, workloadID: String, displayName: String) {
        self.consumer = consumer
        self.workloadID = workloadID
        self.displayName = displayName
        self.keychainService = "\(workloadID).skarbiec-workload"
    }

    /// SubjectPublicKeyInfo Ed25519 public key in PEM format (RFC 7468 §2, RFC 8410 §10.1).
    public func publicKeyPEM() throws -> String {
        let privateKey = try loadOrCreatePrivateKey()
        // Fixed AlgorithmIdentifier + bit-string prefix for Ed25519 SPKI:
        // https://www.rfc-editor.org/rfc/rfc8410#section-10.1
        let prefix = Data([0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00])
        let encoded = (prefix + privateKey.publicKey.rawRepresentation).base64EncodedString(
            options: [.lineLength64Characters, .endLineWithLineFeed]
        )
        return ["-----BEGIN PUBLIC KEY-----", encoded, "-----END PUBLIC KEY-----", ""].joined(separator: "\n")
    }

    /// Rotates the workload Ed25519 signing key in Keychain and returns the new PEM public key.
    public func rotateWorkloadKey() throws -> String {
        let status = SecItemDelete(baseQuery() as CFDictionary)
        guard status == errSecSuccess || status == errSecItemNotFound else {
            throw Failure(
                detail: "The old Skarbiec workload key (service \(keychainService), account \(workloadID)) could not be removed from Keychain (OSStatus \(status))."
            )
        }
        _ = try createPrivateKey()
        return try publicKeyPEM()
    }

    /// Acquires `field` from `item` via the Skarbiec broker at `brokerOrigin`.
    public func acquireValue(from brokerOrigin: URL, item: String, field: String) async throws -> String {
        let privateKey = try loadOrCreatePrivateKey()
        let timestamp = UInt64(Date().timeIntervalSince1970)
        // Unique per-acquisition nonce (RFC 9562 v4 UUID).
        let nonce = UUID().uuidString
        let proof = "SKARBIEC-WORKLOAD-ACQUISITION\0v1\0\(consumer)\0\(item)\0\(field)\0\(workloadID)\0\(timestamp)\0\(nonce)"
        let signature = try privateKey.signature(for: Data(proof.utf8))
            .map { String(format: "%02x", $0) }
            .joined()
        let issue = IssueRequest(
            id: item,
            field: field,
            workloadId: workloadID,
            workloadTimestamp: timestamp,
            workloadNonce: nonce,
            workloadSignature: signature
        )
        let issued: IssueResponse = try await request(
            origin: brokerOrigin,
            path: "/v1/acquisitions",
            method: "POST",
            body: try JSONEncoder().encode(issue),
            bearer: nil,
            as: IssueResponse.self
        )
        let body = try JSONEncoder().encode(["id": item, "field": field])
        let read: ReadResponse = try await request(
            origin: brokerOrigin,
            path: "/v1/acquisitions/read",
            method: "POST",
            body: body,
            bearer: issued.token,
            as: ReadResponse.self
        )
        guard !read.value.isEmpty, !read.value.contains("\r"), !read.value.contains("\n") else {
            throw Failure(detail: "Skarbiec returned an invalid credential for \(item)#\(field).")
        }
        return read.value
    }

    private func request<T: Decodable>(
        origin: URL,
        path: String,
        method: String,
        body: Data?,
        bearer: String?,
        as type: T.Type
    ) async throws -> T {
        var components = URLComponents(url: origin, resolvingAgainstBaseURL: false)
        components?.path = path
        guard let endpoint = components?.url else {
            throw Failure(detail: "Skarbiec endpoint \(origin.absoluteString)\(path) is invalid.")
        }
        var request = URLRequest(url: endpoint)
        request.httpMethod = method
        request.httpBody = body
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        if body != nil {
            request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        }
        request.setValue(consumer, forHTTPHeaderField: "X-Consumer")
        if let bearer {
            request.setValue("Bearer \(bearer)", forHTTPHeaderField: "Authorization")
        }
        let configuration = URLSessionConfiguration.ephemeral
        configuration.timeoutIntervalForRequest = .greatestFiniteMagnitude
        configuration.timeoutIntervalForResource = .greatestFiniteMagnitude
        configuration.urlCache = nil
        let (data, response) = try await URLSession(configuration: configuration).data(for: request)
        guard let http = response as? HTTPURLResponse else {
            throw Failure(detail: "Skarbiec returned a non-HTTP response.")
        }
        // RFC 9110 §15.3: 2xx indicates success (https://www.rfc-editor.org/rfc/rfc9110#section-15.3).
        guard (200..<300).contains(http.statusCode) else {
            let text = String(decoding: data, as: UTF8.self).trimmingCharacters(in: .whitespacesAndNewlines)
            let said = text.isEmpty ? "an empty body" : "the body \(text)"
            throw Failure(detail: "Skarbiec rejected \(displayName) with HTTP \(http.statusCode) and \(said).")
        }
        do {
            return try JSONDecoder().decode(type, from: data)
        } catch {
            throw Failure(detail: "Skarbiec returned an incompatible response: \(error.explained)")
        }
    }

    private func loadOrCreatePrivateKey() throws -> Curve25519.Signing.PrivateKey {
        var query = baseQuery()
        query[kSecReturnData as String] = true
        query[kSecMatchLimit as String] = kSecMatchLimitOne
        var result: CFTypeRef?
        let status = SecItemCopyMatching(query as CFDictionary, &result)
        if status == errSecSuccess {
            guard let data = result as? Data else {
                throw Failure(detail: "The Skarbiec workload key in Keychain holds no data.")
            }
            do {
                return try Curve25519.Signing.PrivateKey(rawRepresentation: data)
            } catch {
                throw Failure(detail: "The Skarbiec workload key in Keychain is not an Ed25519 key: \(error.explained)")
            }
        }
        guard status == errSecItemNotFound else {
            throw Failure(detail: "The Skarbiec workload key could not be read from Keychain (OSStatus \(status)).")
        }
        return try createPrivateKey()
    }

    private func createPrivateKey() throws -> Curve25519.Signing.PrivateKey {
        let key = Curve25519.Signing.PrivateKey()
        var item = baseQuery()
        item[kSecValueData as String] = key.rawRepresentation
        let status = SecItemAdd(item as CFDictionary, nil)
        guard status == errSecSuccess else {
            throw Failure(
                detail: "The Skarbiec workload key could not be saved to Keychain (service \(keychainService), account \(workloadID), OSStatus \(status))."
            )
        }
        return key
    }

    private func baseQuery() -> [String: Any] {
        [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: keychainService,
            kSecAttrAccount as String: workloadID,
        ]
    }
}
