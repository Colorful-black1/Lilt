# Lilt Android release rules.
# Keep local models/JSON paths used through reflection-free JVM code intact and
# let the bundled libraries apply their own consumer rules.
-keep class dev.lilt.player.data.** { *; }
-keep class dev.lilt.player.library.** { *; }
-keepclassmembers class * extends androidx.room.RoomDatabase {
    public static ** getInstance(...);
}
-dontwarn org.conscrypt.**
-dontwarn org.bouncycastle.**
-dontwarn org.openjsse.**
# Ktor's debugger detector references JVM-only management classes that do not
# exist on Android; the detector is unused by the embedded LAN server.
-dontwarn java.lang.management.**
-dontwarn io.ktor.util.debug.**
