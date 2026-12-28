// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathHtConv",
    products: [
        .library(name: "RiceMathHtConv", targets: ["RiceMathHtConv"]),
        .executable(name: "RiceMathHtConvExample", targets: ["RiceMathHtConvExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathHtConv"),
        .target(name: "RiceMathHtConv", dependencies: ["CRiceMathHtConv"]),
        .executableTarget(name: "RiceMathHtConvExample", dependencies: ["RiceMathHtConv"]),
        .testTarget(
            name: "RiceMathHtConvTests",
            dependencies: ["RiceMathHtConv"],
            path: "tests/RiceMathHtConvTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
