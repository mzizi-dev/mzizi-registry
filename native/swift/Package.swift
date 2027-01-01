// swift-tools-version:5.9
// The Swift door to mzizi-core, and the test that holds it to the same answers as Rust, the browser
// and Kotlin. Not published.
import PackageDescription

let package = Package(
  name: "MziziCore",
  platforms: [.iOS(.v15), .macOS(.v12)],
  products: [.library(name: "MziziCore", targets: ["MziziCore"])],
  targets: [
    .systemLibrary(name: "CMziziCore"),
    .target(name: "MziziCore", dependencies: ["CMziziCore"]),
    .testTarget(name: "MziziCoreTests", dependencies: ["MziziCore"]),
  ]
)
