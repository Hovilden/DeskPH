package com.lolmy.streamdeck;

import android.app.admin.DeviceAdminReceiver;

/**
 * Device administrator used only to turn the screen off when the PC is gone.
 * The user must activate it once; no other policy is requested.
 */
public class SleepAdminReceiver extends DeviceAdminReceiver {
}
