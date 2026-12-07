// The origins this package reaches, declared in `origins.json` beside these
// sources and copied into the package's resource bundle, as the Rust client
// reads `rust/origins.json` and the JavaScript one `js/origins.json`.

import Foundation

enum DeclaredOrigins {
    /// Every origin `origins.json` declares, by host, read once per process.
    /// The file is built into the bundle as `Bundle.module` is, so a bundle
    /// without it, or with one that is no object of strings, stops naming
    /// why, as SwiftPM's `Bundle.module` stops when its bundle is missing.
    static let declared: [String: String] = {
        guard let url = Bundle.module.url(forResource: "origins", withExtension: "json") else {
            preconditionFailure("wisent-errors' resource bundle at \(Bundle.module.bundleURL.path) holds no origins.json")
        }
        do {
            return try JSONDecoder().decode([String: String].self, from: Data(contentsOf: url))
        } catch {
            preconditionFailure("\(url.path) is no JSON object of origins by host: \(error)")
        }
    }()

    /// The origin `origins.json` declares for `host`.
    static func origin(_ host: String) -> String {
        guard let origin = declared[host] else {
            preconditionFailure("origins.json declares no origin for \(host)")
        }
        return origin
    }
}
