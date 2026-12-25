# UniFFI + JNA native bridge (package_name in ffi/uniffi.toml)
-keep class com.sun.jna.** { *; }
-keep class * implements com.sun.jna.** { *; }
-keep class run.bespex.daylet.core.** { *; }
-dontwarn java.awt.**
-dontwarn javax.swing.**

# kotlinx.serialization
-keepattributes *Annotation*, InnerClasses
-dontnote kotlinx.serialization.AnnotationsKt
-keepclassmembers class kotlinx.serialization.json.** {
    *** Companion;
}
-keepclasseswithmembers class kotlinx.serialization.json.** {
    kotlinx.serialization.KSerializer serializer(...);
}
-keep,includedescriptorclasses class run.bespex.daylet.**$$serializer { *; }
-keepclassmembers class run.bespex.daylet.** {
    *** Companion;
}
-keepclasseswithmembers class run.bespex.daylet.** {
    kotlinx.serialization.KSerializer serializer(...);
}
