// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathChemProps",
    products: [
        .library(name: "RiceMathChemProps", targets: ["RiceMathChemProps"]),
        .executable(name: "RiceMathChemPropsExample", targets: ["RiceMathChemPropsExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathChemProps", path: "Sources/CRiceMathChemProps"),
        .target(name: "RiceMathChemProps", dependencies: ["CRiceMathChemProps"]),
        .executableTarget(
            name: "RiceMathChemPropsExample",
            dependencies: ["RiceMathChemProps"]),
        .testTarget(
            name: "RiceMathChemPropsTests",
            dependencies: ["RiceMathChemProps"],
            path: "tests/RiceMathChemPropsTests"),
    ],
    swiftLanguageModes: [.v6])
