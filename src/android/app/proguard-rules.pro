# JNA looks for these by their names.
-keep class com.sun.jna.** { *; }
-keep class ch.idev.liftoff.core.** { *; }
-dontwarn java.awt.**
-keepclassmembers class * { @android.webkit.JavascriptInterface <methods>; }
