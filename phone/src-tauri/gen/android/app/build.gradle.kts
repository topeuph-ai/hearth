import java.util.Properties

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("rust")
}

val tauriProperties = Properties().apply {
    val propFile = file("tauri.properties")
    if (propFile.exists()) {
        propFile.inputStream().use { load(it) }
    }
}

android {
    compileSdk = 34
    // Must match the flake's ndkVersion — AGP needs it to locate llvm-strip,
    // otherwise the Rust jniLib is packaged unstripped (~900 MB APK).
    ndkVersion = "28.2.13676358"
    namespace = "uk.topeuph.hearth"
    defaultConfig {
        manifestPlaceholders["usesCleartextTraffic"] = "false"
        applicationId = "uk.topeuph.hearth"
        minSdk = 27
        targetSdk = 34
        versionCode = tauriProperties.getProperty("tauri.android.versionCode", "1").toInt()
        versionName = tauriProperties.getProperty("tauri.android.versionName", "1.0")
    }
    // Hearth: one fixed key for every test build, so each installs over the
    // last and keeps the phone's circles. CI puts it in place from a GitHub
    // secret (see .github/workflows/phone.yml); without it, Android's usual
    // throwaway debug key is used.
    val hearthKeystore = System.getenv("HEARTH_KEYSTORE")
    signingConfigs {
        if (hearthKeystore != null) {
            create("hearth") {
                storeFile = file(hearthKeystore)
                storeType = "pkcs12"
                storePassword = System.getenv("HEARTH_KEYSTORE_PASSWORD")
                keyAlias = "hearth"
                keyPassword = System.getenv("HEARTH_KEYSTORE_PASSWORD")
            }
        }
    }
    buildTypes {
        getByName("debug") {
            if (hearthKeystore != null) signingConfig = signingConfigs.getByName("hearth")
            manifestPlaceholders["usesCleartextTraffic"] = "true"
            isDebuggable = true
            isJniDebuggable = true
            isMinifyEnabled = false
            // Unlike the tauri template, let AGP strip the Rust jniLibs: with the
            // full holochain stack the unstripped debug .so pushes the APK past
            // 900 MB, which won't even install on a stock-sized emulator image.
        }
        getByName("release") {
            // Hearth: the build people download. Not debuggable, so nobody with
            // a USB cable can read what Hearth stores on the phone.
            if (hearthKeystore != null) signingConfig = signingConfigs.getByName("hearth")
            isMinifyEnabled = true
            proguardFiles(
                *fileTree(".") { include("**/*.pro") }
                    .plus(getDefaultProguardFile("proguard-android-optimize.txt"))
                    .toList().toTypedArray()
            )
        }
    }
    kotlinOptions {
        jvmTarget = "1.8"
    }
    buildFeatures {
        buildConfig = true
    }
}

rust {
    rootDirRel = "../../../"
}

dependencies {
    implementation("androidx.webkit:webkit:1.6.1")
    implementation("androidx.appcompat:appcompat:1.6.1")
    implementation("com.google.android.material:material:1.8.0")
    testImplementation("junit:junit:4.13.2")
    androidTestImplementation("androidx.test.ext:junit:1.1.4")
    androidTestImplementation("androidx.test.espresso:espresso-core:3.5.0")
}

apply(from = "tauri.build.gradle.kts")