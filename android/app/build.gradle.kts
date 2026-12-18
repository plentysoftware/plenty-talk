import java.util.Properties

plugins { id("com.android.application") }

// the versions, as 0.20.4 kept them: raising VERSION_NAME on main makes a release of all four (release.yml)
val props = Properties().apply { file("../../gradle.properties").inputStream().use { load(it) } }
fun prop(name: String) = props.getProperty(name)

android {
    namespace = "org.plentysoftware.talk"
    compileSdk = 36
    defaultConfig {
        // the same app IDs as 0.20.4, so each update keeps everything (Plenty Core guide §17)
        applicationId = "org.plentysoftware.talk"
        minSdk = 26
        targetSdk = 36
        versionCode = prop("VERSION_CODE").toInt()
        versionName = prop("VERSION_NAME")
    }
    // one codebase, four apps (design handover §3): one Rust library; each flavour its own ID, name, icon and roles
    flavorDimensions += "app"
    productFlavors {
        create("talk") {
            dimension = "app"
            resValue("string", "app_name", "Plenty Talk")
            resValue("string", "app_home_name", "Talk")
        }
        create("phone") {
            dimension = "app"
            applicationId = "org.plentysoftware.phone"
            versionCode = prop("PHONE_VERSION_CODE").toInt()
            versionName = prop("PHONE_VERSION_NAME")
            resValue("string", "app_name", "Plenty Phone")
            resValue("string", "app_home_name", "Phone")
        }
        create("messages") {
            dimension = "app"
            applicationId = "org.plentysoftware.messages"
            versionCode = prop("MESSAGES_VERSION_CODE").toInt()
            versionName = prop("MESSAGES_VERSION_NAME")
            resValue("string", "app_name", "Plenty Messages")
            resValue("string", "app_home_name", "Messages")
        }
        create("contacts") {
            dimension = "app"
            applicationId = "org.plentysoftware.contacts"
            versionCode = prop("CONTACTS_VERSION_CODE").toInt()
            versionName = prop("CONTACTS_VERSION_NAME")
            resValue("string", "app_name", "Plenty Contacts")
            resValue("string", "app_home_name", "Contacts")
        }
    }
    sourceSets["main"].jniLibs.directories.add("../../crates/app/jniLibs")
    // releases are signed with the Plenty Apps key (alias plenty-maps, as 0.20.4), in GitHub Actions only (its secrets)
    signingConfigs {
        // debug builds (GitHub's and any computer's) signed with one key kept here, so each new debug build installs
        // over the last on the test phone (each GitHub runner made its own key, and Android refused the update). A
        // debug key is no secret: it signs only the .debug apps, never a release
        getByName("debug") {
            storeFile = file("debug.keystore")
            storePassword = "android"
            keyAlias = "androiddebugkey"
            keyPassword = "android"
        }
        create("release") {
            System.getenv("SIGNING_STORE_FILE")?.let { storeFile = file(it) }
            storePassword = System.getenv("SIGNING_STORE_PASSWORD")
            keyAlias = System.getenv("SIGNING_KEY_ALIAS")
            keyPassword = System.getenv("SIGNING_KEY_PASSWORD")
        }
    }
    packaging { jniLibs { useLegacyPackaging = false } }
    // one APK per phone processor, as the family (Declan, 14 December 2026)
    splits {
        abi {
            isEnable = true
            reset()
            include("armeabi-v7a", "x86_64", "arm64-v8a")
            isUniversalApk = false
        }
    }
    buildFeatures { resValues = true }
    buildTypes {
        debug {
            applicationIdSuffix = ".debug"
        }
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            // plenty-shell's classes are reached from Rust by name, and named in the manifest
            proguardFiles("proguard-rules.pro")
            if (System.getenv("SIGNING_STORE_FILE") != null) signingConfig = signingConfigs.getByName("release")
        }
    }
}

dependencies { implementation(project(":shell")) }

// Each processor's APK gets its own version code: the flavour's VERSION_CODE × 10, plus 1 (armeabi-v7a), 2 (x86_64) or
// 3 (arm64-v8a, the highest, so F-Droid gives an arm64 phone the arm64 APK). Every code is above 0.20.4's.
val abiCodes = mapOf("armeabi-v7a" to 1, "x86_64" to 2, "arm64-v8a" to 3)
val baseCodes = mapOf(
    "talk" to prop("VERSION_CODE").toInt(),
    "phone" to prop("PHONE_VERSION_CODE").toInt(),
    "messages" to prop("MESSAGES_VERSION_CODE").toInt(),
    "contacts" to prop("CONTACTS_VERSION_CODE").toInt(),
)
androidComponents {
    onVariants { variant ->
        val base = baseCodes[variant.flavorName] ?: return@onVariants
        variant.outputs.forEach { output ->
            val abi = output.filters
                .find { it.filterType == com.android.build.api.variant.FilterConfiguration.FilterType.ABI }
                ?.identifier
            val extra = abiCodes[abi] ?: return@forEach
            output.versionCode.set(base * 10 + extra)
        }
    }
}
