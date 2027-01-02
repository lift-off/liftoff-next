import org.gradle.api.tasks.testing.logging.TestExceptionFormat

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

/** Raise it before every upload to Google Play. */
val appVersion = "0.15.0"

val repository: File = rootDir.resolve("../..").canonicalFile

/** `-PcoreTargets=arm64-v8a` builds the Rust code only for the emulator and saves time. */
val coreTargets = providers.gradleProperty("coreTargets").orElse("arm64-v8a,armeabi-v7a,x86_64").map { it.split(",") }

android {
    namespace = "ch.idev.liftoff"
    compileSdk = 37
    buildToolsVersion = "36.0.0"
    ndkVersion = "30.0.16248370"

    defaultConfig {
        applicationId = "ch.idev.liftoff.mobile"
        minSdk = 26
        // JNA and Compose bring libraries for more devices, and Android would install the app there.
        ndk { abiFilters += coreTargets.get() }
        targetSdk = 36
        versionName = appVersion
        versionCode = appVersion.split(".").fold(0) { code, part -> code * 100 + part.toInt() }
    }
    androidResources { localeFilters += listOf("en", "de") }
    buildFeatures { buildConfig = true }
    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    testOptions { unitTests.isReturnDefaultValues = true }
    packaging { resources.excludes += "META-INF/{AL2.0,LGPL2.1}" }
}

dependencies {
    implementation(platform("androidx.compose:compose-bom:2026.09.00"))
    implementation("androidx.compose.material3:material3")
    implementation("androidx.activity:activity-compose:1.13.1")
    implementation("net.java.dev.jna:jna:5.19.1@aar")
    testImplementation("junit:junit:4.13.2")
    testImplementation("net.java.dev.jna:jna:5.19.1")
    testImplementation("org.json:json:20250517")
}

/** Runs a script of the repository that writes a folder. */
abstract class ScriptTask : DefaultTask() {
    @get:Input
    abstract val command: ListProperty<String>

    @get:Internal
    abstract val folder: DirectoryProperty

    @get:Input
    abstract val variables: MapProperty<String, String>

    @get:InputFiles
    @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val sources: ConfigurableFileCollection

    @get:OutputDirectory
    abstract val output: DirectoryProperty

    @get:Inject
    abstract val processes: ExecOperations

    @TaskAction
    fun run() {
        processes.exec {
            workingDir(folder)
            environment(variables.get())
            commandLine(command.get() + output.get().asFile.path)
        }
    }
}

val rustSources = fileTree(repository.resolve("src")) {
    include("core/**", "shared/**")
    exclude("**/target/**")
}

val buildBindings = tasks.register<ScriptTask>("buildBindings") {
    description = "Writes the Kotlin interface of the Rust code. It is the same for every target."
    folder = rootDir
    command = listOf("sh", "build-core.sh", "bindings")
    sources.from(rustSources, rootDir.resolve("build-core.sh"), rootDir.resolve("uniffi.toml"), repository.resolve("Cargo.lock"))
}

val buildPages = tasks.register<ScriptTask>("buildPages") {
    description = "Builds the pages, texts and airfoils that Liftoff has for all apps."
    folder = rootDir
    command = listOf("node", "build-assets.mjs")
    sources.from(
        rootDir.resolve("build-assets.mjs"), rootDir.resolve("Web"), rootDir.resolve("Help"), rootDir.resolve("texts.json"),
        rootDir.resolve("THIRD-PARTY.txt"),
        fileTree(repository.resolve("src/ios")) { include("*.mjs", "Web/**", "Help/**", "Liftoff/Localizable.xcstrings") },
        fileTree(repository.resolve("src/desktop/ui")), fileTree(repository.resolve("help")), fileTree(repository.resolve("data/airfoils")),
    )
}

androidComponents {
    onVariants { variant ->
        val name = variant.name.replaceFirstChar(Char::uppercase)
        val buildCore = tasks.register<ScriptTask>("build${name}Core") {
            description = "Builds the Rust code for Android. Always optimized, because the test flight is too slow without."
            folder = rootDir
            command = coreTargets.map { listOf("sh", "build-core.sh", "library") + it.joinToString(",") }
            variables = sdkComponents.ndkDirectory.map { mapOf("ANDROID_NDK" to it.asFile.path, "MIN_SDK" to variant.minSdk.apiLevel.toString()) }
            sources.from(rustSources, rootDir.resolve("build-core.sh"), repository.resolve("Cargo.lock"))
        }
        variant.sources.jniLibs?.addGeneratedSourceDirectory(buildCore, ScriptTask::output)
        variant.sources.kotlin?.addGeneratedSourceDirectory(buildBindings, ScriptTask::output)
        variant.sources.assets?.addGeneratedSourceDirectory(buildPages, ScriptTask::output)
    }
}

tasks.withType<Test>().configureEach {
    dependsOn(buildBindings)
    // The tests run on the computer, with the Rust code for it.
    systemProperty("jna.library.path", repository.resolve("target/release").path)
    systemProperty("liftoff.repository", repository.path)
    testLogging {
        events("failed")
        exceptionFormat = TestExceptionFormat.FULL
    }
}
