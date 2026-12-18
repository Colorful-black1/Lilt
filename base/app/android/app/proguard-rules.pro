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
