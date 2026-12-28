// swift-tools-version:6.0
// Copyright (c) 2026 Kevin J. Rice

import PackageDescription

let package = Package(
    name: "RiceMathPlatesShells",
    products: [
        .library(name: "RiceMathPlatesShells", targets: ["RiceMathPlatesShells"]),
        .executable(name: "RiceMathPlatesShellsExample", targets: ["RiceMathPlatesShellsExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathPlatesShells", path: "Sources/CRiceMathPlatesShells"),
        .target(name: "RiceMathPlatesShells", dependencies: ["CRiceMathPlatesShells"]),
        .executableTarget(
            name: "RiceMathPlatesShellsExample", dependencies: ["RiceMathPlatesShells"]),
        .testTarget(
            name: "RiceMathPlatesShellsTests",
            dependencies: ["RiceMathPlatesShells", "CRiceMathPlatesShells"],
            path: "tests/RiceMathPlatesShellsTests"),
    ],
    swiftLanguageModes: [.v6]
)
