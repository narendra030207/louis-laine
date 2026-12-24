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
import android.util.Base64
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
import androidx.credentials.CredentialManager
import androidx.credentials.GetCredentialRequest
import androidx.credentials.exceptions.GetCredentialCancellationException
import androidx.credentials.exceptions.NoCredentialException
import androidx.lifecycle.lifecycleScope
import com.google.android.libraries.identity.googleid.GetGoogleIdOption
import com.google.android.libraries.identity.googleid.GetSignInWithGoogleOption
import com.google.android.libraries.identity.googleid.GoogleIdTokenCredential
import kotlinx.coroutines.launch
import org.json.JSONObject

typealias BuildConfig = com.louislaine.BuildConfig

private const val GOOGLE_WEB_CLIENT_ID =
    "567971320088-4pj8n1r94hj7t453o17r6i31opm3h5he.apps.googleusercontent.com"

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
            lifecycleScope.launch {
                try {
                    val cm = CredentialManager.create(this@MainActivity)
                    val googleIdOption = GetGoogleIdOption.Builder()
                        .setFilterByAuthorizedAccounts(false)
                        .setServerClientId(GOOGLE_WEB_CLIENT_ID)
                        .setAutoSelectEnabled(false)
                        .build()
                    val request = GetCredentialRequest.Builder()
                        .addCredentialOption(googleIdOption)
                        .build()
                    val result = try {
                        cm.getCredential(this@MainActivity, request)
                    } catch (_: NoCredentialException) {
                        val signInBtnOption = GetSignInWithGoogleOption.Builder(GOOGLE_WEB_CLIENT_ID).build()
                        val fallbackReq = GetCredentialRequest.Builder()
                            .addCredentialOption(signInBtnOption)
                            .build()
                        cm.getCredential(this@MainActivity, fallbackReq)
                    }

                    val cred = GoogleIdTokenCredential.createFrom(result.credential.data)
                    val claims = decodeJwtPayload(cred.idToken)
                    val email = claims.optString("email").ifEmpty { cred.id }
                    val name = claims.optString("name")
                        .ifEmpty { cred.displayName ?: email.substringBefore("@") }
                    val picture = claims.optString("picture")
                        .ifEmpty { cred.profilePictureUri?.toString() ?: "" }

                    val payload = JSONObject().apply {
                        put("email", email)
                        put("name", name)
                        put("picture", picture)
                    }
                    dispatchGoogleSuccess(payload)
                } catch (_: GetCredentialCancellationException) {
                    dispatchGoogleError("Google Sign-In was cancelled.")
                } catch (_: NoCredentialException) {
                    dispatchGoogleError(
                        "No Google account or Android OAuth client found for com.louislaine. Add your Android OAuth client (package com.louislaine) in Google Cloud Console."
                    )
                } catch (e: Exception) {
                    val msg = e.message?.take(220) ?: "Google Sign-In failed on this device."
                    dispatchGoogleError(msg)
                }
            }
        }
    }

    private fun decodeJwtPayload(jwt: String): JSONObject {
        return try {
            val parts = jwt.split(".")
            if (parts.size < 2) return JSONObject()
            val decoded = String(Base64.decode(parts[1], Base64.URL_SAFE or Base64.NO_WRAP or Base64.NO_PADDING))
            JSONObject(decoded)
        } catch (_: Exception) {
            JSONObject()
        }
    }

    private fun dispatchGoogleSuccess(user: JSONObject) {
        val jsonLiteral = user.toString()
        mainHandler.post {
            appWebView?.evaluateJavascript(
                "if(window.__louisNativeGoogleResolve){ const r=window.__louisNativeGoogleResolve; window.__louisNativeGoogleResolve=null; window.__louisNativeGoogleReject=null; r($jsonLiteral); }",
                null,
            )
        }
    }

    private fun dispatchGoogleError(message: String) {
        val quoted = JSONObject.quote(message)
        mainHandler.post {
            appWebView?.evaluateJavascript(
                "if(window.__louisNativeGoogleReject){ const rej=window.__louisNativeGoogleReject; window.__louisNativeGoogleResolve=null; window.__louisNativeGoogleReject=null; rej($quoted); }",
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
}
