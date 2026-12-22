package id.izzudd.inkfront;

import android.content.Context;

/** Hands the app's private files directory to the Rust save layer. */
public class InkBridge {
    private static Context appContext;

    public static void attach(Context context) {
        if (context == null) {
            return;
        }
        appContext = context.getApplicationContext();
        try {
            nativeSetFilesDir(appContext.getFilesDir().getAbsolutePath());
        } catch (Throwable t) {
            android.util.Log.w("INKFRONT", "InkBridge.attach failed", t);
        }
    }

    private static native void nativeSetFilesDir(String path);
}
