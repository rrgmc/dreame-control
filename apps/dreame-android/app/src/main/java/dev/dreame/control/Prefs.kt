package dev.dreame.control

import android.content.Context

/** The app's own settings. The password is never stored; the session token lives in a file. */
class Prefs(context: Context) {
    private val p = context.getSharedPreferences("dreame-control", Context.MODE_PRIVATE)

    var email: String?
        get() = p.getString("email", null)
        set(v) = p.edit().putString("email", v).apply()

    /** The cloud region code, such as "eu"; null tries every region. */
    var region: String?
        get() = p.getString("region", null)
        set(v) = p.edit().putString("region", v).apply()

    /** The robot last used. */
    var device: String?
        get() = p.getString("device", null)
        set(v) = p.edit().putString("device", v).apply()

    /** Tell the user when a job ends, when the robot reports an error, and when it seems stuck. */
    var notify: Boolean
        get() = p.getBoolean("notify", true)
        set(v) = p.edit().putBoolean("notify", v).apply()

    /** Check once a day whether a newer version is out. */
    var updates: Boolean
        get() = p.getBoolean("updates", true)
        set(v) = p.edit().putBoolean("updates", v).apply()

    /** When the last update check started, in seconds since 1970; null before the first. */
    var updateChecked: Long?
        get() = p.getLong("update_checked", -1).takeIf { it >= 0 }
        set(v) = p.edit().putLong("update_checked", v ?: -1).apply()

    /** The update.json the last check read, so a newer version found is known after a restart. */
    var updateManifest: String?
        get() = p.getString("update_manifest", null)
        set(v) = p.edit().putString("update_manifest", v).apply()

    /** The newer version whose notice the user closed; it is not shown again. */
    var updateDismissed: String?
        get() = p.getString("update_dismissed", null)
        set(v) = p.edit().putString("update_dismissed", v).apply()
}
