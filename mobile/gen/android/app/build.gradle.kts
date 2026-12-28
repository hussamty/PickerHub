import java.util.Properties
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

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

/** The number Android goes by, which must grow with every release. Tauri's own is the same for every test version of a
 *  release and for the release itself. Here 2.1.0-beta.2 is 20100302, 2.1.0-rc.1 is 20100601 and 2.1.0 is 20100999. */
fun numberOf(version: String): Int {
    val (release, test) = version.substringBefore("+").split("-", limit = 2).let { it[0] to it.getOrNull(1) }
    val (major, minor, patch) = release.split(".").map(String::toInt)
    val kind = mapOf("alpha" to 0, "beta" to 300, "rc" to 600)
    val last = test?.let { (kind[it.substringBefore(".")] ?: 0) + (it.substringAfter(".", "0").toIntOrNull() ?: 0) } ?: 999
    return major * 10_000_000 + minor * 100_000 + patch * 1_000 + last
}

android {
    compileSdk = 37
    namespace = "org.pickerhub.companion"
    defaultConfig {
        manifestPlaceholders["usesCleartextTraffic"] = "false"
        applicationId = "org.pickerhub.companion"
        minSdk = 26
        targetSdk = 37
        versionName = tauriProperties.getProperty("tauri.android.versionName", "1.0.0")
        versionCode = numberOf(versionName!!)
    }
    buildTypes {
        getByName("debug") {
            manifestPlaceholders["usesCleartextTraffic"] = "true"
            isDebuggable = true
            isJniDebuggable = true
            isMinifyEnabled = false
            packaging {
                jniLibs.keepDebugSymbols.add("*/arm64-v8a/*.so")
                jniLibs.keepDebugSymbols.add("*/armeabi-v7a/*.so")
                jniLibs.keepDebugSymbols.add("*/x86/*.so")
                jniLibs.keepDebugSymbols.add("*/x86_64/*.so")
            }
        }
        getByName("release") {
            optimization {
               enable = true
            }
            proguardFiles(
                *fileTree(".") {
                  include("**/*.pro")
                  exclude("build/**")
                }.files.toTypedArray()
            )
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }
    buildFeatures {
        buildConfig = true
    }
}

kotlin {
    compilerOptions {
        jvmTarget = JvmTarget.JVM_1_8
    }
}

rust {
    rootDirRel = "../../../"
}

dependencies {
    implementation("androidx.webkit:webkit:1.14.0")
    implementation("androidx.appcompat:appcompat:1.7.1")
    implementation("androidx.activity:activity-ktx:1.10.1")
    implementation("com.google.android.material:material:1.12.0")
    implementation("androidx.lifecycle:lifecycle-process:2.10.0")
    testImplementation("junit:junit:4.13.2")
    androidTestImplementation("androidx.test.ext:junit:1.1.4")
    androidTestImplementation("androidx.test.espresso:espresso-core:3.5.0")
}

apply(from = file("tauri.build.gradle.kts"))
