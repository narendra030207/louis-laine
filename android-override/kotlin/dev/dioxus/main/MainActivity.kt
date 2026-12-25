package dev.dioxus.main

import android.animation.ObjectAnimator
import android.animation.ValueAnimator
import android.content.Intent
import android.content.res.Configuration
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.animation.PathInterpolator
import android.webkit.JavascriptInterface
import android.webkit.WebView
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import androidx.activity.OnBackPressedCallback
import androidx.annotation.Keep
import androidx.appcompat.app.AppCompatDelegate
import androidx.browser.customtabs.CustomTabColorSchemeParams
import androidx.browser.customtabs.CustomTabsIntent
import org.json.JSONObject

typealias BuildConfig = com.louislaine.BuildConfig

private const val WEB_APP_AUTH_URL = "https://louis-laine.vercel.app/?mobile_auth=1"

private const val BRIDGE_SETUP_JS = """
window.__louisOpenExternalUrl = function(u) {
    if (window.LouisAndroidBridge) { window.LouisAndroidBridge.openUrl(u); }
};
if (!window.__louisNativeGoogleSignIn) {
    window.__louisNativeGoogleSignIn = function() {
        return new Promise(function(resolve, reject) {
            window.__louisNativeGoogleResolve = resolve;
            window.__louisNativeGoogleReject = reject;
            if (window.LouisAndroidBridge) {
                window.LouisAndroidBridge.signInWithGoogle();
            } else {
                reject('Native Android bridge unavailable');
            }
        });
    };
}
"""

class MainActivity : WryActivity() {
    private var appWebView: WebView? = null
    private var splashOverlay: FrameLayout? = null
    private var barAnimator: ObjectAnimator? = null
    private var splashDismissed = false
    private var pendingWebAuth = false
    private val mainHandler = Handler(Looper.getMainLooper())

    inner class LouisAndroidBridge {
        @Keep
        @JavascriptInterface
        fun openUrl(url: String) {
            mainHandler.post {
                try {
                    val intent = Intent(Intent.ACTION_VIEW, Uri.parse(url))
                    intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                    startActivity(intent)
                } catch (_: Exception) {
                }
            }
        }

        @Keep
        @JavascriptInterface
        fun signInWithGoogle() {
            pendingWebAuth = true
            mainHandler.post {
                try {
                    val dark = isDarkMode()
                    val toolbarColor = Color.parseColor(if (dark) "#080709" else "#f8f5ef")
                    val colorScheme = CustomTabColorSchemeParams.Builder()
                        .setToolbarColor(toolbarColor)
                        .setNavigationBarColor(toolbarColor)
                        .build()
                    val customTabs = CustomTabsIntent.Builder()
                        .setDefaultColorSchemeParams(colorScheme)
                        .setShowTitle(true)
                        .setUrlBarHidingEnabled(true)
                        .build()
                    customTabs.launchUrl(this@MainActivity, Uri.parse(WEB_APP_AUTH_URL))
                } catch (e: Exception) {
                    pendingWebAuth = false
                    dispatchGoogleError(e.message ?: "Unable to open Google login container.")
                }
            }
        }
    }

    private fun handleAuthIntent(intent: Intent?): Boolean {
        val data = intent?.data ?: return false
        if (data.scheme != "louislaine" || data.host != "auth") return false

        val email = data.getQueryParameter("email")?.trim().orEmpty()
        if (email.isEmpty()) return false
        val name = data.getQueryParameter("name")?.trim().orEmpty().ifEmpty { email.substringBefore("@") }
        val picture = data.getQueryParameter("picture")?.trim().orEmpty()
        val provider = data.getQueryParameter("provider")?.trim().orEmpty().ifEmpty { "google" }

        pendingWebAuth = false
        val payload = JSONObject().apply {
            put("email", email)
            put("name", name)
            put("picture", picture)
            put("provider", provider)
        }
        dispatchGoogleSuccess(payload)
        return true
    }

    private fun dispatchGoogleSuccess(user: JSONObject) {
        val jsonLiteral = user.toString()
        mainHandler.post {
            val script = """
                (function() {
                    var u = $jsonLiteral;
                    try {
                        localStorage.setItem('louis_user_email', u.email || '');
                        localStorage.setItem('louis_user_name', u.name || '');
                        localStorage.setItem('louis_user_provider', u.provider || 'google');
                        if (u.picture) {
                            localStorage.setItem('louis_user_picture', u.picture);
                        } else {
                            localStorage.removeItem('louis_user_picture');
                        }
                        window.dispatchEvent(new CustomEvent('louis-auth-changed', { detail: u }));
                    } catch(_) {}
                    if (window.__louisNativeGoogleResolve) {
                        var r = window.__louisNativeGoogleResolve;
                        window.__louisNativeGoogleResolve = null;
                        window.__louisNativeGoogleReject = null;
                        r(u);
                    }
                })();
            """.trimIndent()
            appWebView?.evaluateJavascript(script, null)
        }
    }

    private fun dispatchGoogleError(message: String) {
        val quoted = JSONObject.quote(message)
        mainHandler.post {
            appWebView?.evaluateJavascript(
                "if(window.__louisNativeGoogleReject){ var rej=window.__louisNativeGoogleReject; window.__louisNativeGoogleResolve=null; window.__louisNativeGoogleReject=null; rej($quoted); }",
                null,
            )
        }
    }

    private fun isDarkMode(): Boolean {
        val nightMode = resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK
        return nightMode == Configuration.UI_MODE_NIGHT_YES
    }

    override fun onWebViewCreate(webView: WebView) {
        super.onWebViewCreate(webView)
        appWebView = webView
        webView.isVerticalScrollBarEnabled = false
        webView.isHorizontalScrollBarEnabled = false
        webView.overScrollMode = WebView.OVER_SCROLL_NEVER
        val bg = if (isDarkMode()) "#080709" else "#f8f5ef"
        webView.setBackgroundColor(Color.parseColor(bg))
        webView.alpha = 0f
        webView.addJavascriptInterface(LouisAndroidBridge(), "LouisAndroidBridge")
        webView.evaluateJavascript(BRIDGE_SETUP_JS, null)
    }

    private fun dp(value: Int): Int {
        return TypedValue.applyDimension(
            TypedValue.COMPLEX_UNIT_DIP,
            value.toFloat(),
            resources.displayMetrics,
        ).toInt()
    }

    private fun attachSplashOverlay() {
        val dark = isDarkMode()
        val bgDrawable = GradientDrawable().apply {
            gradientType = GradientDrawable.RADIAL_GRADIENT
            setGradientCenter(0.5f, 0.42f)
            gradientRadius = resources.displayMetrics.heightPixels * (if (dark) 0.68f else 0.72f)
            colors = if (dark) {
                intArrayOf(Color.parseColor("#18131d"), Color.parseColor("#080709"))
            } else {
                intArrayOf(Color.parseColor("#ffffff"), Color.parseColor("#f1ece2"))
            }
        }

        val wordmarkColor = Color.parseColor(if (dark) "#f6f0e6" else "#171419")
        val trackColor = if (dark) Color.argb(46, 212, 175, 106) else Color.argb(51, 166, 124, 46)

        val overlay = FrameLayout(this).apply {
            background = bgDrawable
            isClickable = true
            isFocusable = true
        }

        val stack = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
        }

        val logoView = ImageView(this).apply {
            setImageResource(com.louislaine.R.drawable.splash_ll_monogram)
            scaleType = ImageView.ScaleType.FIT_CENTER
            scaleX = 0.84f
            scaleY = 0.84f
            alpha = 0f
        }
        stack.addView(logoView, LinearLayout.LayoutParams(dp(68), dp(68)))

        val brand = TextView(this).apply {
            text = "LOUIS LAINE"
            setTextColor(wordmarkColor)
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f)
            typeface = Typeface.SERIF
            letterSpacing = 0.38f
            gravity = Gravity.CENTER
            scaleX = 0.84f
            scaleY = 0.84f
            alpha = 0f
        }
        val brandLp = LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.WRAP_CONTENT,
            ViewGroup.LayoutParams.WRAP_CONTENT,
        ).apply { topMargin = dp(20) }
        stack.addView(brand, brandLp)

        val trackWidth = dp(168)
        val trackHeight = dp(3)
        val indicatorWidth = dp(84)

        val progressTrack = FrameLayout(this).apply {
            background = GradientDrawable().apply {
                setColor(trackColor)
                cornerRadius = dp(4).toFloat()
            }
            clipChildren = true
            clipToPadding = true
        }

        val progressBar = View(this).apply {
            background = GradientDrawable(
                GradientDrawable.Orientation.LEFT_RIGHT,
                intArrayOf(
                    Color.parseColor("#b58c48"),
                    Color.parseColor("#f3da9f"),
                    Color.parseColor("#d4af6a"),
                ),
            ).apply {
                cornerRadius = dp(4).toFloat()
            }
            translationX = (-indicatorWidth).toFloat()
        }
        progressTrack.addView(progressBar, FrameLayout.LayoutParams(indicatorWidth, trackHeight))

        val progressLp = LinearLayout.LayoutParams(trackWidth, trackHeight).apply {
            topMargin = dp(20)
        }
        stack.addView(progressTrack, progressLp)

        overlay.addView(
            stack,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.CENTER,
            ),
        )

        addContentView(
            overlay,
            ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT,
            ),
        )
        splashOverlay = overlay

        val easeOut = PathInterpolator(0.2f, 0f, 0f, 1f)
        logoView.animate().scaleX(1f).scaleY(1f).alpha(1f).setDuration(800L).setInterpolator(easeOut).start()
        brand.animate().scaleX(1f).scaleY(1f).alpha(1f).setStartDelay(100L).setDuration(900L).setInterpolator(easeOut).start()

        barAnimator = ObjectAnimator.ofFloat(
            progressBar,
            View.TRANSLATION_X,
            (-indicatorWidth).toFloat(),
            trackWidth.toFloat(),
        ).apply {
            duration = 1450L
            repeatCount = ValueAnimator.INFINITE
            repeatMode = ValueAnimator.RESTART
            interpolator = PathInterpolator(0.65f, 0f, 0.35f, 1f)
            start()
        }

        val startedAt = System.currentTimeMillis()
        val poll = object : Runnable {
            override fun run() {
                if (splashDismissed) return
                val elapsed = System.currentTimeMillis() - startedAt
                val wv = appWebView
                if (wv == null) {
                    if (elapsed > 6000) dismissSplash() else mainHandler.postDelayed(this, 50)
                    return
                }
                wv.evaluateJavascript(
                    "$BRIDGE_SETUP_JS; window.__louisStylesReady === true ? 'ready' : 'wait'"
                ) { raw ->
                    if (raw?.trim('"') == "ready" || elapsed > 6000) {
                        dismissSplash()
                    } else {
                        mainHandler.postDelayed(this, 50)
                    }
                }
            }
        }
        mainHandler.postDelayed(poll, 60)
    }

    private fun dismissSplash() {
        if (splashDismissed) return
        splashDismissed = true
        barAnimator?.cancel()
        barAnimator = null
        val easeOut = PathInterpolator(0.2f, 0f, 0f, 1f)
        appWebView?.animate()?.alpha(1f)?.setDuration(420L)?.setInterpolator(easeOut)?.start()
        val overlay = splashOverlay ?: return
        overlay.animate()
            .alpha(0f)
            .setDuration(450L)
            .setInterpolator(easeOut)
            .withEndAction {
                overlay.visibility = View.GONE
                (overlay.parent as? ViewGroup)?.removeView(overlay)
                splashOverlay = null
            }
            .start()
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        AppCompatDelegate.setDefaultNightMode(AppCompatDelegate.MODE_NIGHT_FOLLOW_SYSTEM)
        super.onCreate(savedInstanceState)
        attachSplashOverlay()
        handleAuthIntent(intent)

        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                val wv = appWebView ?: return
                wv.evaluateJavascript("window.__louisCanGoBack === true ? 'yes' : 'no'") { raw ->
                    if (raw?.trim('"') == "yes") {
                        wv.evaluateJavascript("window.dispatchEvent(new Event('louis-android-back'));", null)
                    } else if (wv.canGoBack()) {
                        wv.goBack()
                    }
                }
            }
        })
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        handleAuthIntent(intent)
    }

    override fun onResume() {
        super.onResume()
        if (pendingWebAuth) {
            mainHandler.postDelayed({
                if (pendingWebAuth) {
                    pendingWebAuth = false
                    dispatchGoogleError("Sign-in cancelled before completion.")
                }
            }, 500L)
        }
    }
}
