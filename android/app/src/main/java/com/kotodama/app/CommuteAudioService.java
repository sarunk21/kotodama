package com.kotodama.app;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.pm.ServiceInfo;
import android.media.AudioAttributes;
import android.media.AudioFocusRequest;
import android.media.AudioManager;
import android.media.MediaMetadata;
import android.media.session.MediaSession;
import android.media.session.PlaybackState;
import android.os.Build;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.os.PowerManager;
import android.os.SystemClock;
import android.speech.tts.TextToSpeech;
import android.speech.tts.UtteranceProgressListener;
import android.speech.tts.Voice;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Set;

/**
 * Hands-free Android Foreground Service for Kotodama Commute / Audio Shadowing Mode (v0.9.0).
 * Supports screen-off playback, Bluetooth helmet intercom MediaSession controls (Play/Pause/Next/Prev),
 * dual TTS engines (ja-JP + id-ID), Bluetooth disconnect auto-pause, Google Maps transient focus replay,
 * and battery-safe WakeLock + sleep timer.
 */
public class CommuteAudioService extends Service {
    public static final String ACTION_START = "com.kotodama.app.commute.START";
    public static final String ACTION_PLAY = "com.kotodama.app.commute.PLAY";
    public static final String ACTION_PAUSE = "com.kotodama.app.commute.PAUSE";
    public static final String ACTION_TOGGLE = "com.kotodama.app.commute.TOGGLE";
    public static final String ACTION_NEXT = "com.kotodama.app.commute.NEXT";
    public static final String ACTION_PREV = "com.kotodama.app.commute.PREV";
    public static final String ACTION_STOP = "com.kotodama.app.commute.STOP";
    public static final String ACTION_UPDATE_CONFIG = "com.kotodama.app.commute.UPDATE_CONFIG";

    public static final String EXTRA_PLAYLIST_JSON = "playlistJson";
    public static final String EXTRA_START_INDEX = "startIndex";
    public static final String EXTRA_RATE = "rate";
    public static final String EXTRA_ID_RATE = "idRate";
    public static final String EXTRA_PAUSE_MS = "pauseMs";
    public static final String EXTRA_REPEAT_JP = "repeatJp";
    public static final String EXTRA_INCLUDE_EXAMPLE = "includeExample";
    public static final String EXTRA_TIMER_MINUTES = "timerMinutes";
    public static final String EXTRA_VOICE_JP = "voiceJp";
    public static final String EXTRA_VOICE_ID = "voiceId";
    public static final String EXTRA_QUIZ_MODE = "quizMode";
    // Same wording as i18n::COMMUTE_QUIZ_HIDDEN in the app.
    private static final String QUIZ_HIDDEN_TITLE = "Apa bahasa Jepangnya?";
    public static final String EXTRA_FOLLOW_MODE = "followMode";

    private static final String CHANNEL_ID = "kotodama_commute";
    private static final int NOTIF_ID = 901;

    public interface StateListener {
        void onStateChanged(JSONObject state);
    }

    private static volatile StateListener stateListener;
    private static volatile JSONObject lastState = new JSONObject();

    public static void setStateListener(StateListener listener) {
        stateListener = listener;
    }

    public static JSONObject getLastStateSnapshot() {
        return lastState;
    }

    private static class Track {
        String guid;
        String term;
        String readingKana;
        String jpTts;
        String meaningDisplay;
        String idTts;
        String exampleJp;
        String exampleId;
    }

    private final Handler mainHandler = new Handler(Looper.getMainLooper());
    private final List<Track> tracks = new ArrayList<>();
    private int currentIndex = 0;
    private int completedCount = 0;
    private float speechRate = 1.0f;
    private float idSpeechRate = 1.2f;
    private int pauseMs = 2500;
    private int repeatJp = 1;
    private boolean includeExample = false;
    private boolean quizMode = false; // meaning first, pause to answer, then Japanese
    private boolean followMode = false; // pause after the Japanese so the rider can repeat it aloud
    private int timerMinutes = 0;
    private String voiceJpName = "";
    private String voiceIdName = "";

    private boolean isPlaying = false;
    private boolean pausedByTransientFocus = false;
    private String currentPhase = "idle";
    private long trackStartedAtMs = 0L;
    private int stepGen = 0;

    private TextToSpeech ttsJp;
    private TextToSpeech ttsId;
    private boolean jpReady = false;
    private boolean idReady = false;
    private boolean jpOffline = false;
    private boolean idOffline = false;

    private MediaSession mediaSession;
    private AudioManager audioManager;
    private AudioFocusRequest focusRequest;
    private PowerManager.WakeLock wakeLock;
    private boolean noisyReceiverRegistered = false;
    private Runnable pendingStepRunnable = null;
    private Runnable sleepTimerRunnable = null;

    private final BroadcastReceiver noisyReceiver = new BroadcastReceiver() {
        @Override
        public void onReceive(Context context, Intent intent) {
            if (AudioManager.ACTION_AUDIO_BECOMING_NOISY.equals(intent.getAction())) {
                // Helmet intercom / Bluetooth headset disconnected -> immediately pause!
                pausePlayback(false);
            }
        }
    };

    private final AudioManager.OnAudioFocusChangeListener focusListener = focusChange -> {
        mainHandler.post(() -> {
            if (focusChange == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT
                    || focusChange == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK) {
                // Google Maps turn-by-turn voice or incoming call -> pause & auto-replay card after!
                if (isPlaying) {
                    pausedByTransientFocus = true;
                    pausePlayback(true);
                }
            } else if (focusChange == AudioManager.AUDIOFOCUS_GAIN) {
                if (pausedByTransientFocus) {
                    pausedByTransientFocus = false;
                    resumePlayback(true);
                }
            } else if (focusChange == AudioManager.AUDIOFOCUS_LOSS) {
                pausedByTransientFocus = false;
                pausePlayback(false);
            }
        });
    };

    @Override
    public void onCreate() {
        super.onCreate();
        audioManager = (AudioManager) getSystemService(Context.AUDIO_SERVICE);
        PowerManager pm = (PowerManager) getSystemService(Context.POWER_SERVICE);
        if (pm != null) {
            wakeLock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "kotodama:commute_audio");
            wakeLock.setReferenceCounted(false);
        }
        createNotificationChannel();
        initMediaSession();
        initTtsEngines();
        registerReceiver(noisyReceiver, new IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY));
        noisyReceiverRegistered = true;
    }

    private void createNotificationChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            NotificationChannel ch = new NotificationChannel(
                    CHANNEL_ID,
                    "Mode Motor (Audio Shadowing)",
                    NotificationManager.IMPORTANCE_LOW
            );
            ch.setDescription("Pemutar shadowing hands-free Kotodama untuk layar mati & headset Bluetooth");
            ch.setShowBadge(false);
            NotificationManager nm = getSystemService(NotificationManager.class);
            if (nm != null) {
                nm.createNotificationChannel(ch);
            }
        }
    }

    private void initMediaSession() {
        mediaSession = new MediaSession(this, "KotodamaCommute");
        mediaSession.setFlags(
                MediaSession.FLAG_HANDLES_MEDIA_BUTTONS | MediaSession.FLAG_HANDLES_TRANSPORT_CONTROLS
        );
        mediaSession.setCallback(new MediaSession.Callback() {
            @Override
            public void onPlay() {
                resumePlayback(false);
            }

            @Override
            public void onPause() {
                pausedByTransientFocus = false;
                pausePlayback(false);
            }

            @Override
            public void onSkipToNext() {
                skipNext();
            }

            @Override
            public void onSkipToPrevious() {
                skipPrevSmart();
            }

            @Override
            public void onStop() {
                stopCommuteService();
            }
        });
        mediaSession.setActive(true);
    }

    private void initTtsEngines() {
        AudioAttributes attrs = new AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_MEDIA)
                .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
                .build();

        ttsJp = new TextToSpeech(this, status -> {
            if (status == TextToSpeech.SUCCESS && ttsJp != null) {
                ttsJp.setAudioAttributes(attrs);
                int res = ttsJp.setLanguage(Locale.JAPAN);
                jpReady = res != TextToSpeech.LANG_MISSING_DATA && res != TextToSpeech.LANG_NOT_SUPPORTED;
                applySelectedVoice(ttsJp, voiceJpName, Locale.JAPAN);
                jpOffline = checkOfflineVoice(ttsJp, "ja");
                ttsJp.setOnUtteranceProgressListener(makeUtteranceListener());
                emitState();
                if (isPlaying && "waiting_tts".equals(currentPhase)) {
                    playCurrentTrack(0);
                }
            }
        });

        ttsId = new TextToSpeech(this, status -> {
            if (status == TextToSpeech.SUCCESS && ttsId != null) {
                ttsId.setAudioAttributes(attrs);
                Locale idLoc = new Locale("id", "ID");
                int res = ttsId.setLanguage(idLoc);
                idReady = res != TextToSpeech.LANG_MISSING_DATA && res != TextToSpeech.LANG_NOT_SUPPORTED;
                applySelectedVoice(ttsId, voiceIdName, idLoc);
                idOffline = checkOfflineVoice(ttsId, "id");
                ttsId.setOnUtteranceProgressListener(makeUtteranceListener());
                emitState();
            }
        });
    }

    private void applySelectedVoice(TextToSpeech engine, String voiceName, Locale fallbackLocale) {
        if (engine == null) return;
        try {
            if (voiceName != null && !voiceName.trim().isEmpty()) {
                Set<Voice> voices = engine.getVoices();
                if (voices != null) {
                    for (Voice v : voices) {
                        if (v != null && voiceName.equals(v.getName())) {
                            engine.setVoice(v);
                            return;
                        }
                    }
                }
            }
            engine.setLanguage(fallbackLocale);
        } catch (Exception ignored) {
        }
    }

    private boolean checkOfflineVoice(TextToSpeech engine, String langPrefix) {
        try {
            Set<Voice> voices = engine.getVoices();
            if (voices == null) return false;
            for (Voice v : voices) {
                if (v == null || v.getLocale() == null) continue;
                String vLang = v.getLocale().getLanguage();
                boolean langMatch = langPrefix.equalsIgnoreCase(vLang)
                        || ("id".equalsIgnoreCase(langPrefix) && "in".equalsIgnoreCase(vLang));
                if (!langMatch) continue;
                if (!v.isNetworkConnectionRequired()) {
                    Set<String> feats = v.getFeatures();
                    if (feats == null || !feats.contains(TextToSpeech.Engine.KEY_FEATURE_NOT_INSTALLED)) {
                        return true;
                    }
                }
            }
        } catch (Exception ignored) {
        }
        return false;
    }

    private UtteranceProgressListener makeUtteranceListener() {
        return new UtteranceProgressListener() {
            @Override
            public void onStart(String utteranceId) {}

            @Override
            public void onDone(String utteranceId) {
                mainHandler.post(() -> handleUtteranceDone(utteranceId));
            }

            @Override
            public void onError(String utteranceId) {
                mainHandler.post(() -> handleUtteranceDone(utteranceId));
            }
        };
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        if (intent == null) {
            return START_NOT_STICKY;
        }
        String action = intent.getAction();
        if (ACTION_START.equals(action)) {
            parsePlaylist(intent.getStringExtra(EXTRA_PLAYLIST_JSON));
            int startIdx = intent.getIntExtra(EXTRA_START_INDEX, 0);
            speechRate = clampFloat(intent.getFloatExtra(EXTRA_RATE, 1.0f), 0.7f, 1.4f);
            idSpeechRate = clampFloat(intent.getFloatExtra(EXTRA_ID_RATE, 1.2f), 0.8f, 2.0f);
            pauseMs = Math.max(1000, Math.min(6000, intent.getIntExtra(EXTRA_PAUSE_MS, 2500)));
            repeatJp = intent.getIntExtra(EXTRA_REPEAT_JP, 1) >= 2 ? 2 : 1;
            includeExample = intent.getBooleanExtra(EXTRA_INCLUDE_EXAMPLE, false);
            timerMinutes = Math.max(0, intent.getIntExtra(EXTRA_TIMER_MINUTES, 0));
            quizMode = intent.getBooleanExtra(EXTRA_QUIZ_MODE, false);
            followMode = intent.getBooleanExtra(EXTRA_FOLLOW_MODE, false);
            String vJp = intent.getStringExtra(EXTRA_VOICE_JP);
            String vId = intent.getStringExtra(EXTRA_VOICE_ID);
            voiceJpName = vJp != null ? vJp : "";
            voiceIdName = vId != null ? vId : "";
            if (jpReady) applySelectedVoice(ttsJp, voiceJpName, Locale.JAPAN);
            if (idReady) applySelectedVoice(ttsId, voiceIdName, new Locale("id", "ID"));
            if (tracks.isEmpty()) {
                stopCommuteService();
                return START_NOT_STICKY;
            }
            currentIndex = Math.max(0, Math.min(tracks.size() - 1, startIdx));
            completedCount = 0;
            pausedByTransientFocus = false;
            startForegroundCompat();
            scheduleSleepTimer();
            startPlayback();
        } else if (ACTION_PLAY.equals(action)) {
            resumePlayback(false);
        } else if (ACTION_PAUSE.equals(action)) {
            pausedByTransientFocus = false;
            pausePlayback(false);
        } else if (ACTION_TOGGLE.equals(action)) {
            if (isPlaying) {
                pausedByTransientFocus = false;
                pausePlayback(false);
            } else {
                resumePlayback(false);
            }
        } else if (ACTION_NEXT.equals(action)) {
            skipNext();
        } else if (ACTION_PREV.equals(action)) {
            skipPrevSmart();
        } else if (ACTION_UPDATE_CONFIG.equals(action)) {
            if (intent.hasExtra(EXTRA_RATE)) {
                speechRate = clampFloat(intent.getFloatExtra(EXTRA_RATE, speechRate), 0.7f, 1.4f);
            }
            if (intent.hasExtra(EXTRA_ID_RATE)) {
                idSpeechRate = clampFloat(intent.getFloatExtra(EXTRA_ID_RATE, idSpeechRate), 0.8f, 2.0f);
            }
            if (intent.hasExtra(EXTRA_PAUSE_MS)) {
                pauseMs = Math.max(1000, Math.min(6000, intent.getIntExtra(EXTRA_PAUSE_MS, pauseMs)));
            }
            if (intent.hasExtra(EXTRA_REPEAT_JP)) {
                repeatJp = intent.getIntExtra(EXTRA_REPEAT_JP, repeatJp) >= 2 ? 2 : 1;
            }
            if (intent.hasExtra(EXTRA_INCLUDE_EXAMPLE)) {
                includeExample = intent.getBooleanExtra(EXTRA_INCLUDE_EXAMPLE, includeExample);
            }
            if (intent.hasExtra(EXTRA_TIMER_MINUTES)) {
                timerMinutes = Math.max(0, intent.getIntExtra(EXTRA_TIMER_MINUTES, timerMinutes));
                scheduleSleepTimer();
            }
            if (intent.hasExtra(EXTRA_FOLLOW_MODE)) {
                followMode = intent.getBooleanExtra(EXTRA_FOLLOW_MODE, followMode);
            }
            if (intent.hasExtra(EXTRA_QUIZ_MODE)) {
                quizMode = intent.getBooleanExtra(EXTRA_QUIZ_MODE, quizMode);
            }
            if (intent.hasExtra(EXTRA_VOICE_JP)) {
                String vJp = intent.getStringExtra(EXTRA_VOICE_JP);
                voiceJpName = vJp != null ? vJp : "";
                if (jpReady) applySelectedVoice(ttsJp, voiceJpName, Locale.JAPAN);
            }
            if (intent.hasExtra(EXTRA_VOICE_ID)) {
                String vId = intent.getStringExtra(EXTRA_VOICE_ID);
                voiceIdName = vId != null ? vId : "";
                if (idReady) applySelectedVoice(ttsId, voiceIdName, new Locale("id", "ID"));
            }
            emitState();
        } else if (ACTION_STOP.equals(action)) {
            stopCommuteService();
        }
        return START_NOT_STICKY;
    }

    private void parsePlaylist(String json) {
        tracks.clear();
        if (json == null || json.isEmpty()) return;
        try {
            JSONArray arr = new JSONArray(json);
            for (int i = 0; i < arr.length(); i++) {
                JSONObject o = arr.getJSONObject(i);
                Track t = new Track();
                t.guid = o.optString("guid", "");
                t.term = o.optString("term", "");
                t.readingKana = o.optString("reading_kana", "");
                t.jpTts = o.optString("jp_tts", t.term);
                t.meaningDisplay = o.optString("meaning_display", "");
                t.idTts = o.optString("id_tts", t.meaningDisplay);
                t.exampleJp = o.isNull("example_jp") ? null : o.optString("example_jp", null);
                t.exampleId = o.isNull("example_id") ? null : o.optString("example_id", null);
                if (!t.jpTts.isEmpty()) {
                    tracks.add(t);
                }
            }
        } catch (Exception ignored) {
        }
    }

    private void startForegroundCompat() {
        Notification notif = buildNotification();
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            startForeground(NOTIF_ID, notif, ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK);
        } else {
            startForeground(NOTIF_ID, notif);
        }
    }

    private void scheduleSleepTimer() {
        if (sleepTimerRunnable != null) {
            mainHandler.removeCallbacks(sleepTimerRunnable);
            sleepTimerRunnable = null;
        }
        if (timerMinutes > 0) {
            sleepTimerRunnable = this::stopCommuteService;
            mainHandler.postDelayed(sleepTimerRunnable, timerMinutes * 60_000L);
        }
    }

    private void requestAudioFocus() {
        if (audioManager == null) return;
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            AudioAttributes attrs = new AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_MEDIA)
                    .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
                    .build();
            focusRequest = new AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
                    .setAudioAttributes(attrs)
                    .setAcceptsDelayedFocusGain(true)
                    .setOnAudioFocusChangeListener(focusListener)
                    .build();
            audioManager.requestAudioFocus(focusRequest);
        } else {
            audioManager.requestAudioFocus(
                    focusListener, AudioManager.STREAM_MUSIC, AudioManager.AUDIOFOCUS_GAIN
            );
        }
    }

    private void abandonAudioFocus() {
        if (audioManager == null) return;
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && focusRequest != null) {
            audioManager.abandonAudioFocusRequest(focusRequest);
        } else {
            audioManager.abandonAudioFocus(focusListener);
        }
    }

    private void acquireWakeLock() {
        if (wakeLock != null && !wakeLock.isHeld()) {
            // Safety cap: 3 hours max continuous WakeLock
            wakeLock.acquire(3 * 60 * 60 * 1000L);
        }
    }

    private void releaseWakeLock() {
        if (wakeLock != null && wakeLock.isHeld()) {
            wakeLock.release();
        }
    }

    private void cancelPendingSteps() {
        stepGen += 1;
        if (pendingStepRunnable != null) {
            mainHandler.removeCallbacks(pendingStepRunnable);
            pendingStepRunnable = null;
        }
        if (ttsJp != null) ttsJp.stop();
        if (ttsId != null) ttsId.stop();
    }

    private void startPlayback() {
        if (tracks.isEmpty()) return;
        isPlaying = true;
        requestAudioFocus();
        acquireWakeLock();
        updateMediaSessionState();
        updateNotification();
        if (!jpReady) {
            currentPhase = "waiting_tts";
            emitState();
            return;
        }
        playCurrentTrack(0);
    }

    private void resumePlayback(boolean replayFromStart) {
        if (tracks.isEmpty()) return;
        isPlaying = true;
        requestAudioFocus();
        acquireWakeLock();
        updateMediaSessionState();
        updateNotification();
        if (!jpReady) {
            currentPhase = "waiting_tts";
            emitState();
            return;
        }
        playCurrentTrack(0);
    }

    private void pausePlayback(boolean keepFocus) {
        isPlaying = false;
        cancelPendingSteps();
        releaseWakeLock();
        if (!keepFocus) {
            abandonAudioFocus();
        }
        currentPhase = "paused";
        updateMediaSessionState();
        updateNotification();
        emitState();
    }

    private void skipNext() {
        if (tracks.isEmpty()) return;
        cancelPendingSteps();
        currentIndex = (currentIndex + 1) % tracks.size();
        if (isPlaying) {
            playCurrentTrack(0);
        } else {
            updateMediaSessionState();
            updateNotification();
            emitState();
        }
    }

    private void skipPrevSmart() {
        if (tracks.isEmpty()) return;
        cancelPendingSteps();
        long elapsed = SystemClock.elapsedRealtime() - trackStartedAtMs;
        if (isPlaying && elapsed > 2500L) {
            // Smart Prev: restart current card from beginning when >2.5s into track
            playCurrentTrack(0);
            return;
        }
        currentIndex = (currentIndex - 1 + tracks.size()) % tracks.size();
        if (isPlaying) {
            playCurrentTrack(0);
        } else {
            updateMediaSessionState();
            updateNotification();
            emitState();
        }
    }

    private void playCurrentTrack(int jpPass) {
        if (!isPlaying || tracks.isEmpty()) return;
        cancelPendingSteps();
        final int gen = stepGen;
        Track t = tracks.get(currentIndex);
        if (jpPass == 0) {
            trackStartedAtMs = SystemClock.elapsedRealtime();
            if (quizMode) {
                askMeaning(gen);
                return;
            }
        }
        speakJapanese(gen, jpPass);
    }

    private void askMeaning(int gen) {
        Track t = tracks.get(currentIndex);
        currentPhase = "ask";
        updateMediaSessionState();
        updateNotification();
        emitState();
        if (ttsId != null && idReady && t.idTts != null && !t.idTts.isEmpty()) {
            ttsId.setSpeechRate(idSpeechRate);
            ttsId.speak(t.idTts, TextToSpeech.QUEUE_FLUSH, null, gen + ":ask");
        } else {
            scheduleStep(gen, 1200, () -> enterAnswerPause(gen));
        }
    }

    private void enterAnswerPause(int gen) {
        if (!isPlaying || gen != stepGen) return;
        currentPhase = "answer";
        emitState();
        scheduleStep(gen, pauseMs, () -> speakJapanese(gen, 0));
    }

    private void afterJapanese(int gen) {
        if (!quizMode) {
            enterShadowPause(gen);
            return;
        }
        Track t = tracks.get(currentIndex);
        if (includeExample && t.exampleJp != null && !t.exampleJp.isEmpty()) {
            scheduleStep(gen, 650, () -> speakExampleJp(gen));
        } else {
            finishCurrentTrack(gen);
        }
    }

    private void speakJapanese(int gen, int jpPass) {
        if (!isPlaying || gen != stepGen || tracks.isEmpty()) return;
        Track t = tracks.get(currentIndex);
        currentPhase = "jp";
        updateMediaSessionState();
        updateNotification();
        emitState();

        if (ttsJp != null && jpReady) {
            ttsJp.setSpeechRate(speechRate);
            String uid = gen + ":jp:" + jpPass;
            ttsJp.speak(t.jpTts, TextToSpeech.QUEUE_FLUSH, null, uid);
        } else {
            scheduleStep(gen, 1200, () -> afterJapanese(gen));
        }
    }

    private void handleUtteranceDone(String utteranceId) {
        if (!isPlaying || utteranceId == null || tracks.isEmpty()) return;
        String[] parts = utteranceId.split(":");
        if (parts.length < 2) return;
        int gen;
        try {
            gen = Integer.parseInt(parts[0]);
        } catch (NumberFormatException e) {
            return;
        }
        if (gen != stepGen) return;

        String tag = parts[1];
        Track t = tracks.get(currentIndex);
        if ("jp".equals(tag)) {
            int pass = parts.length >= 3 ? Integer.parseInt(parts[2]) : 0;
            if (pass + 1 < repeatJp) {
                scheduleStep(gen, 850, () -> playCurrentTrack(pass + 1));
            } else {
                afterJapanese(gen);
            }
        } else if ("ask".equals(tag)) {
            enterAnswerPause(gen);
        } else if ("id".equals(tag)) {
            if (includeExample && t.exampleJp != null && !t.exampleJp.isEmpty()) {
                scheduleStep(gen, 650, () -> speakExampleJp(gen));
            } else {
                finishCurrentTrack(gen);
            }
        } else if ("ex_jp".equals(tag)) {
            currentPhase = "pause";
            emitState();
            scheduleStep(gen, pauseMs, () -> speakExampleId(gen));
        } else if ("ex_id".equals(tag)) {
            finishCurrentTrack(gen);
        }
    }

    private void enterShadowPause(int gen) {
        if (!isPlaying || gen != stepGen) return;
        if (!followMode) {
            speakIndonesianMeaning(gen);
            return;
        }
        currentPhase = "pause";
        emitState();
        scheduleStep(gen, pauseMs, () -> speakIndonesianMeaning(gen));
    }

    private void speakIndonesianMeaning(int gen) {
        if (!isPlaying || gen != stepGen || tracks.isEmpty()) return;
        Track t = tracks.get(currentIndex);
        currentPhase = "id";
        emitState();
        if (ttsId != null && idReady && t.idTts != null && !t.idTts.isEmpty()) {
            ttsId.setSpeechRate(idSpeechRate);
            ttsId.speak(t.idTts, TextToSpeech.QUEUE_FLUSH, null, gen + ":id");
        } else if (includeExample && t.exampleJp != null && !t.exampleJp.isEmpty()) {
            scheduleStep(gen, 650, () -> speakExampleJp(gen));
        } else {
            finishCurrentTrack(gen);
        }
    }

    private void speakExampleJp(int gen) {
        if (!isPlaying || gen != stepGen || tracks.isEmpty()) return;
        Track t = tracks.get(currentIndex);
        currentPhase = "example_jp";
        emitState();
        if (ttsJp != null && jpReady && t.exampleJp != null && !t.exampleJp.isEmpty()) {
            ttsJp.setSpeechRate(speechRate);
            ttsJp.speak(t.exampleJp, TextToSpeech.QUEUE_FLUSH, null, gen + ":ex_jp");
        } else {
            finishCurrentTrack(gen);
        }
    }

    private void speakExampleId(int gen) {
        if (!isPlaying || gen != stepGen || tracks.isEmpty()) return;
        Track t = tracks.get(currentIndex);
        currentPhase = "example_id";
        emitState();
        if (ttsId != null && idReady && t.exampleId != null && !t.exampleId.isEmpty()) {
            ttsId.setSpeechRate(idSpeechRate);
            ttsId.speak(t.exampleId, TextToSpeech.QUEUE_FLUSH, null, gen + ":ex_id");
        } else {
            finishCurrentTrack(gen);
        }
    }

    private void finishCurrentTrack(int gen) {
        if (!isPlaying || gen != stepGen || tracks.isEmpty()) return;
        completedCount += 1;
        emitState();
        scheduleStep(gen, 900, () -> {
            if (!isPlaying || gen != stepGen || tracks.isEmpty()) return;
            currentIndex = (currentIndex + 1) % tracks.size();
            playCurrentTrack(0);
        });
    }

    private void scheduleStep(int gen, long delayMs, Runnable task) {
        if (pendingStepRunnable != null) {
            mainHandler.removeCallbacks(pendingStepRunnable);
        }
        pendingStepRunnable = () -> {
            if (gen == stepGen && isPlaying) {
                task.run();
            }
        };
        mainHandler.postDelayed(pendingStepRunnable, delayMs);
    }

    private boolean isAnswerHidden() {
        return quizMode && ("ask".equals(currentPhase) || "answer".equals(currentPhase));
    }

    private void updateMediaSessionState() {
        if (mediaSession == null) return;
        long actions = PlaybackState.ACTION_PLAY
                | PlaybackState.ACTION_PAUSE
                | PlaybackState.ACTION_PLAY_PAUSE
                | PlaybackState.ACTION_SKIP_TO_NEXT
                | PlaybackState.ACTION_SKIP_TO_PREVIOUS
                | PlaybackState.ACTION_STOP;
        int state = isPlaying ? PlaybackState.STATE_PLAYING : PlaybackState.STATE_PAUSED;
        mediaSession.setPlaybackState(
                new PlaybackState.Builder()
                        .setActions(actions)
                        .setState(state, currentIndex, speechRate)
                        .build()
        );
        if (!tracks.isEmpty()) {
            Track t = tracks.get(currentIndex);
            String title = t.term;
            if (!t.readingKana.isEmpty() && !t.readingKana.equals(t.term)) {
                title = t.term + " (" + t.readingKana + ")";
            }
            if (isAnswerHidden()) title = QUIZ_HIDDEN_TITLE;
            mediaSession.setMetadata(
                    new MediaMetadata.Builder()
                            .putString(MediaMetadata.METADATA_KEY_TITLE, title)
                            .putString(MediaMetadata.METADATA_KEY_ARTIST, t.meaningDisplay)
                            .putString(MediaMetadata.METADATA_KEY_ALBUM, "Kotodama · Mode Motor")
                            .build()
            );
        }
    }

    private Notification buildNotification() {
        Intent openIntent = new Intent(this, MainActivity.class);
        openIntent.setFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP | Intent.FLAG_ACTIVITY_CLEAR_TOP);
        PendingIntent contentPi = PendingIntent.getActivity(
                this, 0, openIntent, PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT
        );

        PendingIntent prevPi = serviceActionPi(ACTION_PREV, 1);
        PendingIntent togglePi = serviceActionPi(ACTION_TOGGLE, 2);
        PendingIntent nextPi = serviceActionPi(ACTION_NEXT, 3);

        String title = "Kotodama · Mode Motor";
        String text = "Audio Shadowing siap";
        if (!tracks.isEmpty()) {
            Track t = tracks.get(currentIndex);
            title = t.term + (t.readingKana.isEmpty() || t.readingKana.equals(t.term) ? "" : " · " + t.readingKana);
            if (isAnswerHidden()) title = QUIZ_HIDDEN_TITLE;
            text = t.meaningDisplay + "  (" + (currentIndex + 1) + "/" + tracks.size() + ")";
        }

        Notification.Builder b = Build.VERSION.SDK_INT >= Build.VERSION_CODES.O
                ? new Notification.Builder(this, CHANNEL_ID)
                : new Notification.Builder(this);

        b.setSmallIcon(R.mipmap.ic_launcher)
                .setContentTitle(title)
                .setContentText(text)
                .setContentIntent(contentPi)
                .setOngoing(isPlaying)
                .setOnlyAlertOnce(true)
                .setVisibility(Notification.VISIBILITY_PUBLIC)
                .addAction(new Notification.Action.Builder(
                        android.R.drawable.ic_media_previous, "Sebelumnya", prevPi).build())
                .addAction(new Notification.Action.Builder(
                        isPlaying ? android.R.drawable.ic_media_pause : android.R.drawable.ic_media_play,
                        isPlaying ? "Jeda" : "Putar", togglePi).build())
                .addAction(new Notification.Action.Builder(
                        android.R.drawable.ic_media_next, "Berikutnya", nextPi).build());

        Notification.MediaStyle style = new Notification.MediaStyle()
                .setShowActionsInCompactView(0, 1, 2);
        if (mediaSession != null) {
            style.setMediaSession(mediaSession.getSessionToken());
        }
        b.setStyle(style);
        return b.build();
    }

    private PendingIntent serviceActionPi(String action, int reqCode) {
        Intent i = new Intent(this, CommuteAudioService.class);
        i.setAction(action);
        return PendingIntent.getService(
                this, reqCode, i, PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT
        );
    }

    private void updateNotification() {
        NotificationManager nm = (NotificationManager) getSystemService(Context.NOTIFICATION_SERVICE);
        if (nm != null && !tracks.isEmpty()) {
            nm.notify(NOTIF_ID, buildNotification());
        }
    }

    private void emitState() {
        try {
            JSONObject obj = new JSONObject();
            obj.put("active", !tracks.isEmpty());
            obj.put("playing", isPlaying);
            obj.put("index", currentIndex);
            obj.put("total", tracks.size());
            obj.put("completedCount", completedCount);
            obj.put("phase", currentPhase);
            obj.put("jpReady", jpReady);
            obj.put("idReady", idReady);
            obj.put("jpOffline", jpOffline);
            obj.put("idOffline", idOffline);
            if (!tracks.isEmpty() && currentIndex < tracks.size()) {
                obj.put("currentGuid", tracks.get(currentIndex).guid);
            } else {
                obj.put("currentGuid", "");
            }
            lastState = obj;
            StateListener l = stateListener;
            if (l != null) {
                l.onStateChanged(obj);
            }
        } catch (Exception ignored) {
        }
    }

    private void stopCommuteService() {
        isPlaying = false;
        pausedByTransientFocus = false;
        cancelPendingSteps();
        if (sleepTimerRunnable != null) {
            mainHandler.removeCallbacks(sleepTimerRunnable);
            sleepTimerRunnable = null;
        }
        releaseWakeLock();
        abandonAudioFocus();
        tracks.clear();
        currentIndex = 0;
        currentPhase = "idle";
        emitState();
        stopForeground(true);
        stopSelf();
    }

    private static float clampFloat(float v, float min, float max) {
        return Math.max(min, Math.min(max, v));
    }

    @Override
    public void onDestroy() {
        cancelPendingSteps();
        if (sleepTimerRunnable != null) {
            mainHandler.removeCallbacks(sleepTimerRunnable);
        }
        releaseWakeLock();
        abandonAudioFocus();
        if (noisyReceiverRegistered) {
            try {
                unregisterReceiver(noisyReceiver);
            } catch (Exception ignored) {
            }
            noisyReceiverRegistered = false;
        }
        if (mediaSession != null) {
            mediaSession.setActive(false);
            mediaSession.release();
            mediaSession = null;
        }
        if (ttsJp != null) {
            ttsJp.shutdown();
            ttsJp = null;
        }
        if (ttsId != null) {
            ttsId.shutdown();
            ttsId = null;
        }
        super.onDestroy();
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }
}
