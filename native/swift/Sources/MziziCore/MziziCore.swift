import CMziziCore

/// One call for every part: what it was given and what the person did go in, what to draw comes out.
public enum MziziCore {
  /// - Parameters:
  ///   - part: the part's name, such as `registration`
  ///   - input: its `props`, the `state` it gave last time and an `event`, as JSON
  /// - Returns: the new `state`, the `view` to draw and what to tell the app, as JSON
  public static func step(_ part: String, _ input: String) -> String {
    guard let answer = mzizi_core_step(part, input) else {
      preconditionFailure("mzizi-core gave no answer")
    }
    defer { mzizi_core_free(answer) }
    return String(cString: answer)
  }
}
