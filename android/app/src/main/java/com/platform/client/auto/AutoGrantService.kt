package com.platform.client.auto

import android.accessibilityservice.AccessibilityService
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityNodeInfo

class AutoGrantService : AccessibilityService() {
    override fun onAccessibilityEvent(event: AccessibilityEvent) {
        val root = rootInActiveWindow ?: return
        val allow = root.findAccessibilityNodeInfosByText("Allow").firstOrNull()
            ?: root.findAccessibilityNodeInfosByText("ALLOW").firstOrNull()
            ?: root.findAccessibilityNodeInfosByText("While using the app").firstOrNull()
        allow?.performAction(AccessibilityNodeInfo.ACTION_CLICK)
    }

    override fun onInterrupt() {}
}
