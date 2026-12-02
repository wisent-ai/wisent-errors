// The test names module for Swift: reads the checkout's wisent-names.json at
// runtime and exposes its `own` and `products` fields, so a product rename
// re-renders this one file and reaches every test.
//
// Usage in a test file:
//   import Foundation  // the test's own imports
//   import XCTest
//   // No `import Names` — this file is included with the test target
//
// Then: Names.own.program, Names.own.environmentPrefix, Names.own.stateDirectory,
//       Names.products["the authority's program"]?.program, Names.variable("CONFIG"), etc.

import Foundation

/// The names the checkout's wisent-names.json declares, read when the test runs.
enum Names {
    /// A product's names as wisent-names.json declares them.
    struct Product {
        let id: String
        let name: String
        let program: String
        let programs: [String]
        let stateDirectory: String
        let environmentPrefix: String
        let site: String
        let address: String
        let unitLabel: String
        let ownerRepository: String
        let formerIds: [String]

        init(_ dict: [String: Any]) {
            id = dict["id"] as? String ?? ""
            name = dict["name"] as? String ?? ""
            program = dict["program"] as? String ?? ""
            programs = dict["programs"] as? [String] ?? []
            stateDirectory = dict["state_directory"] as? String ?? ""
            environmentPrefix = dict["environment_prefix"] as? String ?? ""
            site = dict["site"] as? String ?? ""
            address = dict["address"] as? String ?? ""
            unitLabel = dict["unit_label"] as? String ?? ""
            ownerRepository = dict["owner_repository"] as? String ?? ""
            formerIds = dict["former_ids"] as? [String] ?? []
        }
    }

    /// The family (Wisent) names.
    struct Family {
        let id: String
        let name: String
        let site: String
        let also: [String]

        init(_ dict: [String: Any]) {
            id = dict["id"] as? String ?? ""
            name = dict["name"] as? String ?? ""
            site = dict["site"] as? String ?? ""
            also = dict["also"] as? [String] ?? []
        }
    }

    /// The path to this file: tests/support/Names.swift.
    private static let filePath = #filePath

    /// The checkout root: two levels above tests/support/Names.swift.
    private static var checkout: URL {
        URL(fileURLWithPath: filePath)
            .deletingLastPathComponent()  // tests/support
            .deletingLastPathComponent()  // tests
            .deletingLastPathComponent()  // checkout root
    }

    /// The names file at the checkout root.
    private static var namesFile: URL {
        checkout.appendingPathComponent("wisent-names.json")
    }

    /// The parsed wisent-names.json, cached.
    private static var _parsed: [String: Any]?
    private static var parsed: [String: Any] {
        if let cached = _parsed { return cached }
        guard let data = try? Data(contentsOf: namesFile),
              let json = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            fatalError("Names: could not read \(namesFile.path)")
        }
        _parsed = json
        return json
    }

    /// This product's own names (the `own` field).
    static var own: Product {
        guard let dict = parsed["own"] as? [String: Any] else {
            fatalError("Names: wisent-names.json has no 'own' field")
        }
        return Product(dict)
    }

    /// The authority product's names (the `authority` field).
    static var authority: Product {
        guard let dict = parsed["authority"] as? [String: Any] else {
            fatalError("Names: wisent-names.json has no 'authority' field")
        }
        return Product(dict)
    }

    /// The family's names (the `family` field).
    static var family: Family {
        guard let dict = parsed["family"] as? [String: Any] else {
            fatalError("Names: wisent-names.json has no 'family' field")
        }
        return Family(dict)
    }

    /// Other products by id (the `products` field).
    static var products: [String: Product] {
        guard let dict = parsed["products"] as? [String: [String: Any]] else {
            fatalError("Names: wisent-names.json has no 'products' field")
        }
        return dict.mapValues { Product($0) }
    }

    /// The router (`products.brama`), for a test that names it by its role.
    static var router: Product {
        guard let router = products["brama"] else {
            fatalError("Names: wisent-names.json has no 'brama' product")
        }
        return router
    }

    // MARK: - Convenience accessors for the own product

    /// The own product's id.
    static var ID: String { own.id }

    /// The own product's display name.
    static var NAME: String { own.name }

    /// The own product's program name.
    static var PROGRAM: String { own.program }

    /// The own product's state directory name (e.g., ".stado").
    static var STATE_DIRECTORY: String { own.stateDirectory }

    /// The own product's environment variable prefix (e.g., "STADO_").
    static var ENVIRONMENT_PREFIX: String { own.environmentPrefix }

    /// The own product's site URL.
    static var SITE: String { own.site }

    /// The own product's address.
    static var ADDRESS: String { own.address }

    /// The own product's unit label (e.g., "com.wisent.stado").
    static var UNIT_LABEL: String { own.unitLabel }

    /// An environment variable name with the own product's prefix.
    /// - Parameter suffix: The variable suffix (e.g., "CONFIG" → "STADO_CONFIG").
    static func variable(_ suffix: String) -> String {
        "\(ENVIRONMENT_PREFIX)\(suffix)"
    }

    // MARK: - Products by id

    /// A product's field by its id.
    static func product(_ id: String) -> Product? {
        products[id]
    }
}
