plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

android {
    namespace = "org.lbrynode.droid"
    compileSdk = 34
    defaultConfig {
        // Bleibt für immer so: An Kennung und Unterschrift erkennt Android, dass eine neue Version zur installierten App gehört.
        applicationId = "org.lbryoxide.app"
        minSdk = 24
        targetSdk = 34
        versionCode = 12
        versionName = "0.7.5"
        buildConfigField("long", "BUILT", "${System.currentTimeMillis() / 1000}L")
    }
    buildTypes {
        release {
            // Nur der Testschlüssel des Baurechners. Die feste Unterschrift kommt erst danach in einem eigenen Schritt dazu (release.yml),
            // so bekommt kein Bauwerkzeug den geheimen Schlüssel zu sehen.
            signingConfig = signingConfigs.getByName("debug")
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions { jvmTarget = "17" }
    buildFeatures {
        compose = true
        buildConfig = true
    }
    // Eine APK je Prozessor: arm64 fürs Handy, x86_64 nur für den Prüflauf auf dem Emulator
    splits {
        abi {
            isEnable = true
            reset()
            include("arm64-v8a", "x86_64")
            isUniversalApk = false
        }
    }
    lint { checkReleaseBuilds = false }
    // KDF ist ein eigenes Programm: Es muss als Datei auf dem Handy liegen, damit Android es startet
    packaging { jniLibs.useLegacyPackaging = true }
}

dependencies {
    val bom = platform("androidx.compose:compose-bom:2024.09.03")
    implementation(bom)
    implementation("androidx.compose.foundation:foundation")
    implementation("androidx.compose.ui:ui")
    implementation("androidx.activity:activity-compose:1.9.2")
    implementation("androidx.core:core-ktx:1.13.1")
    implementation("androidx.media3:media3-exoplayer:1.4.1")
    implementation("androidx.media3:media3-exoplayer-hls:1.4.1")
    implementation("androidx.media3:media3-ui:1.4.1")
    // Studio: schneiden und gestalten mit den Bausteinen von Android
    implementation("androidx.media3:media3-transformer:1.4.1")
    implementation("androidx.media3:media3-effect:1.4.1")
    implementation("io.coil-kt:coil-compose:2.7.0")
}
