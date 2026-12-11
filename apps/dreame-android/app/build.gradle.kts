import java.util.Properties

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.android)
    alias(libs.plugins.kotlin.compose)
}

// Release signing comes from keystore.properties next to settings.gradle.kts (git-ignored):
// storeFile, storePassword, keyAlias, keyPassword. Without it, from the environment variables
// DREAME_KEYSTORE_FILE, DREAME_KEYSTORE_PASSWORD, DREAME_KEY_ALIAS and DREAME_KEY_PASSWORD
// (the release workflow sets them from secrets). Without either, the release build is signed
// with the debug key, so it still installs for testing.
val keystore = rootProject.file("keystore.properties").takeIf { it.isFile }?.let { f ->
    Properties().apply { f.inputStream().use { load(it) } }
} ?: System.getenv("DREAME_KEYSTORE_FILE")?.takeIf { it.isNotBlank() }?.let { file ->
    Properties().apply {
        setProperty("storeFile", file)
        setProperty("storePassword", System.getenv("DREAME_KEYSTORE_PASSWORD") ?: "")
        setProperty("keyAlias", System.getenv("DREAME_KEY_ALIAS") ?: "")
        // A PKCS12 key usually shares the store's password; a blank key password uses it.
        val keyPassword = System.getenv("DREAME_KEY_PASSWORD")?.takeIf { it.isNotBlank() }
        setProperty("keyPassword", keyPassword ?: System.getenv("DREAME_KEYSTORE_PASSWORD") ?: "")
    }
}

// The version is the release tag's: the release workflow passes -PappVersion=X.Y.Z. A local build
// takes the workspace version from Cargo.toml, so it still installs over a released APK.
val appVersion = (findProperty("appVersion") as String?)?.takeIf { it.isNotBlank() }
    ?: rootProject.file("../../Cargo.toml").readLines()
        .dropWhile { it.trim() != "[workspace.package]" }.drop(1)
        .takeWhile { !it.startsWith("[") }
        .firstNotNullOfOrNull { Regex("""^version\s*=\s*"(.+)"""").find(it)?.groupValues?.get(1) }
    ?: "0.0.0"
val (versionMajor, versionMinor, versionPatch) =
    appVersion.substringBefore('-').split('.').map { it.toInt() }

android {
    namespace = "dev.dreame.control"
    compileSdk = 36

    defaultConfig {
        applicationId = "dev.dreame.control"
        minSdk = 26
        targetSdk = 36
        // versionCode grows with each release: 1.2.3 becomes 10203.
        versionCode = (versionMajor * 10_000 + versionMinor * 100 + versionPatch).coerceAtLeast(1)
        versionName = appVersion
    }

    signingConfigs {
        if (keystore != null) {
            create("release") {
                storeFile = rootProject.file(keystore.getProperty("storeFile"))
                storePassword = keystore.getProperty("storePassword")
                keyAlias = keystore.getProperty("keyAlias")
                keyPassword = keystore.getProperty("keyPassword")
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            signingConfig = signingConfigs.findByName("release") ?: signingConfigs.getByName("debug")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
    }

    packaging {
        // The Rust library is already stripped and optimised by cargo.
        jniLibs.useLegacyPackaging = false
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17)
    }
}

dependencies {
    // UniFFI's generated Kotlin calls the Rust library through JNA and exposes async functions
    // as suspend functions.
    implementation(libs.jna) { artifact { name = "jna"; type = "aar" } }
    implementation(libs.kotlinx.coroutines.android)

    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.lifecycle.runtime.compose)
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.foundation)
    implementation(libs.androidx.compose.material3)
    implementation(libs.androidx.compose.material.icons.extended)
}
