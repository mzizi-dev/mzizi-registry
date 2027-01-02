// The Kotlin door to mzizi-core, and the test that holds it to the same answers as Rust, the
// browser and Swift. Not published.
buildscript {
    repositories {
        mavenCentral()
    }
    dependencies {
        classpath("org.jetbrains.kotlin:kotlin-gradle-plugin:2.5.0")
    }
}

apply(plugin = "org.jetbrains.kotlin.jvm")

dependencies {
    // JNA calls C from the JVM and from Android, so an Android app uses this same file.
    "implementation"("net.java.dev.jna:jna:5.19.1")
    "testImplementation"("org.jetbrains.kotlin:kotlin-test-junit5:2.5.0")
    "testImplementation"("org.jetbrains.kotlinx:kotlinx-serialization-json:1.13.0")
    "testRuntimeOnly"("org.junit.platform:junit-platform-launcher")
}

tasks.withType<Test>().configureEach {
    useJUnitPlatform()
    // Where `cargo build -p mzizi-core-host` leaves the library.
    val target = System.getenv("CARGO_TARGET_DIR") ?: "$rootDir/../../mzizi-rs/target"
    systemProperty("jna.library.path", "$target/debug")
    systemProperty("mzizi.cases", "$rootDir/../../__tests__/fixtures/core")
    // The answers come from the library, which Gradle can't see change.
    outputs.upToDateWhen { false }
    testLogging { events("passed", "failed") }
}
