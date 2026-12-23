package id.izzudd.inkfront;

import android.app.Activity;
import android.content.Context;
import android.os.Build;

/** Hands the app's private files directory and lifecycle callbacks to the Rust layer. */
public class InkBridge {
    private static Context appContext;
    private static MainActivity mainActivity;

    public static void attach(MainActivity activity) {
        if (activity == null) {
            return;
        }
        mainActivity = activity;
        appContext = activity.getApplicationContext();
        try {
            nativeSetFilesDir(appContext.getFilesDir().getAbsolutePath());
        } catch (Throwable t) {
            android.util.Log.w("INKFRONT", "InkBridge.attach failed", t);
        }
    }

    public static void notifyBackPressed() {
        try {
            nativeOnBack();
        } catch (Throwable t) {
            android.util.Log.w("INKFRONT", "InkBridge.notifyBackPressed failed", t);
        }
    }

    public static void exitGame() {
        final MainActivity act = mainActivity;
        if (act == null) {
            return;
        }
        act.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.LOLLIPOP) {
                    act.finishAndRemoveTask();
                } else {
                    act.finish();
                }
            }
        });
    }

    private static native void nativeSetFilesDir(String path);
    private static native void nativeOnBack();
}
