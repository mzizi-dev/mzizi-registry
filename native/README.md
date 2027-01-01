# Mzizi's rules from Kotlin and Swift

A part's rules (what can be chosen, how many, what it comes to, when it can be sent) are written once, in `mzizi-rs/crates/mzizi-core`. This folder is how Kotlin and Swift reach them: one call, through the C interface in `mzizi-rs/crates/mzizi-core-host/include/mzizi_core.h`.

```kotlin
val answer = MziziCore.step("registration", """{"props": …, "state": …, "event": …}""")
```

```swift
let answer = MziziCore.step("registration", #"{"props": …, "state": …, "event": …}"#)
```

The answer holds the `view` to draw, the `state` to keep and hand back next time, and what to tell the app. Nothing is kept between calls. The drawing belongs to the app: Compose or SwiftUI, not HTML.

## What is proved, and what isn't

- **Proved in CI:** Kotlin (on a JVM) and Swift (on macOS) give the recorded answer to every case in `__tests__/fixtures/core`, the file Rust and the browser are held to as well. The core also compiles for an Android phone and an iPhone.
- **Not tested yet:** running on a phone or a simulator, a Compose or SwiftUI drawing, and packages an app could install. Those come with the native set, after version 5.

## Run it

```bash
cargo build --manifest-path mzizi-rs/Cargo.toml -p mzizi-core-host
(cd native/kotlin && gradle test)
(cd native/swift && swift test -Xlinker -L../../mzizi-rs/target/debug)
```
