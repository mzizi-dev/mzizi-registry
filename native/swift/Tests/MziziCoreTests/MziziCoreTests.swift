import Foundation
import XCTest

@testable import MziziCore

/// Every part's recorded answers, which Rust, the browser and Kotlin are held to as well.
final class MziziCoreTests: XCTestCase {
  private let cases = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent()
    .appendingPathComponent("../../../../__tests__/fixtures/core")
    .standardizedFileURL

  private func object(_ text: String) throws -> NSDictionary {
    try XCTUnwrap(JSONSerialization.jsonObject(with: Data(text.utf8)) as? NSDictionary)
  }

  func testGivesTheRecordedAnswerToEveryCase() throws {
    let files = try FileManager.default.contentsOfDirectory(
      at: cases, includingPropertiesForKeys: nil
    ).filter { $0.lastPathComponent.hasSuffix(".cases.json") }
    var ran = 0
    for file in files {
      let part = file.lastPathComponent.replacingOccurrences(of: ".cases.json", with: "")
      let all = try object(String(contentsOf: file, encoding: .utf8))
      for one in try XCTUnwrap(all["cases"] as? [NSDictionary]) {
        let input = try JSONSerialization.data(withJSONObject: XCTUnwrap(one["input"]))
        let answer = MziziCore.step(part, String(decoding: input, as: UTF8.self))
        XCTAssertEqual(
          try object(answer), one["output"] as? NSDictionary,
          "\(part): \(one["say"] as? String ?? "")")
        ran += 1
      }
    }
    XCTAssertGreaterThan(ran, 0, "no cases were found")
    print("\(ran) cases, \(files.count) part(s)")
  }

  func testAnswersAWrongInputInsteadOfStoppingTheApp() throws {
    for input in ["", "{", "no"] {
      XCTAssertNotNil(try object(MziziCore.step("registration", input))["error"], input)
    }
    XCTAssertNotNil(try object(MziziCore.step("nothing", "{}"))["error"])
  }
}
