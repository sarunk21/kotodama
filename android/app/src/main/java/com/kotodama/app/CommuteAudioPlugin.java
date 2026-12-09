package com.kotodama.app;

import android.content.Context;
import android.content.Intent;
import android.os.Build;
import android.speech.tts.TextToSpeech;
import android.speech.tts.Voice;
import com.getcapacitor.JSArray;
import com.getcapacitor.JSObject;
import com.getcapacitor.Plugin;
import com.getcapacitor.PluginCall;
import com.getcapacitor.PluginMethod;
import com.getcapacitor.annotation.CapacitorPlugin;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import java.util.Locale;
import java.util.Set;

/**
 * Capacitor native bridge for Kotodama Commute / Audio Shadowing Mode (v0.9.0).
 */
@CapacitorPlugin(name = "CommuteAudio")
public class CommuteAudioPlugin extends Plugin {
    private TextToSpeech previewTts;
    private boolean previewTtsReady = false;

    @Override
    public void load() {
        CommuteAudioService.setStateListener(state -> {
            try {
                JSObject payload = JSObject.fromJSONObject(state);
                notifyListeners("commuteState", payload);
            } catch (Exception ignored) {
            }
        });
    }

    @Override
    protected void handleOnDestroy() {
        if (previewTts != null) {
            try {
                previewTts.stop();
                previewTts.shutdown();
            } catch (Exception ignored) {
            }
            previewTts = null;
            previewTtsReady = false;
        }
        super.handleOnDestroy();
    }

    @PluginMethod
    public void start(PluginCall call) {
        Context ctx = getContext();
        Intent i = new Intent(ctx, CommuteAudioService.class);
        i.setAction(CommuteAudioService.ACTION_START);
        i.putExtra(CommuteAudioService.EXTRA_PLAYLIST_JSON, call.getString("playlistJson", "[]"));
        i.putExtra(CommuteAudioService.EXTRA_START_INDEX, call.getInt("startIndex", 0));
        Double rate = call.getDouble("rate", 1.0);
        i.putExtra(CommuteAudioService.EXTRA_RATE, rate != null ? rate.floatValue() : 1.0f);
        Double idRate = call.getDouble("idRate", 1.2);
        i.putExtra(CommuteAudioService.EXTRA_ID_RATE, idRate != null ? idRate.floatValue() : 1.2f);
        i.putExtra(CommuteAudioService.EXTRA_PAUSE_MS, call.getInt("pauseMs", 2500));
        i.putExtra(CommuteAudioService.EXTRA_REPEAT_JP, call.getInt("repeatJp", 1));
        i.putExtra(CommuteAudioService.EXTRA_INCLUDE_EXAMPLE, Boolean.TRUE.equals(call.getBoolean("includeExample", false)));
        i.putExtra(CommuteAudioService.EXTRA_TIMER_MINUTES, call.getInt("timerMinutes", 0));
        i.putExtra(CommuteAudioService.EXTRA_VOICE_JP, call.getString("voiceJp", ""));
        i.putExtra(CommuteAudioService.EXTRA_VOICE_ID, call.getString("voiceId", ""));
        i.putExtra(CommuteAudioService.EXTRA_QUIZ_MODE, Boolean.TRUE.equals(call.getBoolean("quizMode", false)));
        i.putExtra(CommuteAudioService.EXTRA_FOLLOW_MODE, Boolean.TRUE.equals(call.getBoolean("followMode", false)));
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            ctx.startForegroundService(i);
        } else {
            ctx.startService(i);
        }
        call.resolve();
    }

    @PluginMethod
    public void pause(PluginCall call) {
        sendSimpleAction(CommuteAudioService.ACTION_PAUSE);
        call.resolve();
    }

    @PluginMethod
    public void resume(PluginCall call) {
        sendSimpleAction(CommuteAudioService.ACTION_PLAY);
        call.resolve();
    }

    @PluginMethod
    public void next(PluginCall call) {
        sendSimpleAction(CommuteAudioService.ACTION_NEXT);
        call.resolve();
    }

    @PluginMethod
    public void prev(PluginCall call) {
        sendSimpleAction(CommuteAudioService.ACTION_PREV);
        call.resolve();
    }

    @PluginMethod
    public void stop(PluginCall call) {
        sendSimpleAction(CommuteAudioService.ACTION_STOP);
        call.resolve();
    }

    @PluginMethod
    public void updateConfig(PluginCall call) {
        Context ctx = getContext();
        Intent i = new Intent(ctx, CommuteAudioService.class);
        i.setAction(CommuteAudioService.ACTION_UPDATE_CONFIG);
        if (call.hasOption("rate")) {
            Double rate = call.getDouble("rate", 1.0);
            i.putExtra(CommuteAudioService.EXTRA_RATE, rate != null ? rate.floatValue() : 1.0f);
        }
        if (call.hasOption("idRate")) {
            Double idRate = call.getDouble("idRate", 1.2);
            i.putExtra(CommuteAudioService.EXTRA_ID_RATE, idRate != null ? idRate.floatValue() : 1.2f);
        }
        if (call.hasOption("pauseMs")) {
            i.putExtra(CommuteAudioService.EXTRA_PAUSE_MS, call.getInt("pauseMs", 2500));
        }
        if (call.hasOption("repeatJp")) {
            i.putExtra(CommuteAudioService.EXTRA_REPEAT_JP, call.getInt("repeatJp", 1));
        }
        if (call.hasOption("includeExample")) {
            i.putExtra(CommuteAudioService.EXTRA_INCLUDE_EXAMPLE, Boolean.TRUE.equals(call.getBoolean("includeExample", false)));
        }
        if (call.hasOption("timerMinutes")) {
            i.putExtra(CommuteAudioService.EXTRA_TIMER_MINUTES, call.getInt("timerMinutes", 0));
        }
        if (call.hasOption("followMode")) {
            i.putExtra(CommuteAudioService.EXTRA_FOLLOW_MODE, Boolean.TRUE.equals(call.getBoolean("followMode", false)));
        }
        if (call.hasOption("quizMode")) {
            i.putExtra(CommuteAudioService.EXTRA_QUIZ_MODE, Boolean.TRUE.equals(call.getBoolean("quizMode", false)));
        }
        if (call.hasOption("voiceJp")) {
            i.putExtra(CommuteAudioService.EXTRA_VOICE_JP, call.getString("voiceJp", ""));
        }
        if (call.hasOption("voiceId")) {
            i.putExtra(CommuteAudioService.EXTRA_VOICE_ID, call.getString("voiceId", ""));
        }
        ctx.startService(i);
        call.resolve();
    }

    @PluginMethod
    public void getState(PluginCall call) {
        try {
            JSONObject snap = CommuteAudioService.getLastStateSnapshot();
            call.resolve(JSObject.fromJSONObject(snap));
        } catch (Exception e) {
            call.resolve(new JSObject());
        }
    }

    @PluginMethod
    public void checkOfflineVoices(PluginCall call) {
        final TextToSpeech[] holder = new TextToSpeech[1];
        holder[0] = new TextToSpeech(getContext(), status -> {
            JSObject res = new JSObject();
            boolean jpAvail = false;
            boolean idAvail = false;
            boolean jpOff = false;
            boolean idOff = false;
            if (status == TextToSpeech.SUCCESS && holder[0] != null) {
                try {
                    int rJp = holder[0].isLanguageAvailable(Locale.JAPAN);
                    int rId = holder[0].isLanguageAvailable(new Locale("id", "ID"));
                    jpAvail = rJp >= TextToSpeech.LANG_AVAILABLE;
                    idAvail = rId >= TextToSpeech.LANG_AVAILABLE;
                    Set<Voice> voices = holder[0].getVoices();
                    if (voices != null) {
                        for (Voice v : voices) {
                            if (v == null || v.getLocale() == null || v.isNetworkConnectionRequired()) continue;
                            Set<String> feats = v.getFeatures();
                            if (feats != null && feats.contains(TextToSpeech.Engine.KEY_FEATURE_NOT_INSTALLED)) continue;
                            String lang = v.getLocale().getLanguage();
                            if ("ja".equalsIgnoreCase(lang)) jpOff = true;
                            if ("id".equalsIgnoreCase(lang) || "in".equalsIgnoreCase(lang)) idOff = true;
                        }
                    }
                } catch (Exception ignored) {
                }
                holder[0].shutdown();
            }
            res.put("jpAvailable", jpAvail);
            res.put("idAvailable", idAvail);
            res.put("jpOffline", jpOff);
            res.put("idOffline", idOff);
            call.resolve(res);
        });
    }

    @PluginMethod
    public void listVoices(PluginCall call) {
        final TextToSpeech[] holder = new TextToSpeech[1];
        holder[0] = new TextToSpeech(getContext(), status -> {
            JSObject res = new JSObject();
            JSArray jpArr = new JSArray();
            JSArray idArr = new JSArray();
            if (status == TextToSpeech.SUCCESS && holder[0] != null) {
                try {
                    Set<Voice> voices = holder[0].getVoices();
                    List<Voice> jpList = new ArrayList<>();
                    List<Voice> idList = new ArrayList<>();
                    if (voices != null) {
                        for (Voice v : voices) {
                            if (v == null || v.getLocale() == null) continue;
                            Set<String> feats = v.getFeatures();
                            if (feats != null && feats.contains(TextToSpeech.Engine.KEY_FEATURE_NOT_INSTALLED)) {
                                continue;
                            }
                            String lang = v.getLocale().getLanguage();
                            if ("ja".equalsIgnoreCase(lang)) {
                                jpList.add(v);
                            } else if ("id".equalsIgnoreCase(lang) || "in".equalsIgnoreCase(lang)) {
                                idList.add(v);
                            }
                        }
                    }
                    Comparator<Voice> cmp = (a, b) -> {
                        int offCmp = Boolean.compare(a.isNetworkConnectionRequired(), b.isNetworkConnectionRequired());
                        if (offCmp != 0) return offCmp;
                        return a.getName().compareToIgnoreCase(b.getName());
                    };
                    jpList.sort(cmp);
                    idList.sort(cmp);

                    for (int idx = 0; idx < jpList.size(); idx++) {
                        Voice v = jpList.get(idx);
                        boolean offline = !v.isNetworkConnectionRequired();
                        JSObject item = new JSObject();
                        item.put("name", v.getName());
                        item.put("offline", offline);
                        item.put("label", formatVoiceLabel(idx + 1, v.getName(), offline));
                        jpArr.put(item);
                    }
                    for (int idx = 0; idx < idList.size(); idx++) {
                        Voice v = idList.get(idx);
                        boolean offline = !v.isNetworkConnectionRequired();
                        JSObject item = new JSObject();
                        item.put("name", v.getName());
                        item.put("offline", offline);
                        item.put("label", formatVoiceLabel(idx + 1, v.getName(), offline));
                        idArr.put(item);
                    }
                } catch (Exception ignored) {
                }
                holder[0].shutdown();
            }
            res.put("jp", jpArr);
            res.put("id", idArr);
            call.resolve(res);
        });
    }

    private static String formatVoiceLabel(int num, String rawName, boolean offline) {
        String code = rawName != null ? rawName : "";
        String[] parts = code.split("-");
        String shortCode = code;
        for (int i = 0; i < parts.length; i++) {
            if ("x".equalsIgnoreCase(parts[i]) && i + 1 < parts.length) {
                shortCode = parts[i + 1];
                break;
            }
        }
        if (shortCode.length() > 14) {
            shortCode = shortCode.substring(0, 14);
        }
        String mode = offline ? "Offline" : "Online";
        return "Suara " + num + " · " + shortCode + " (" + mode + ")";
    }

    @PluginMethod
    public void testVoice(PluginCall call) {
        String lang = call.getString("lang", "id-ID");
        String voiceName = call.getString("voiceName", "");
        String text = call.getString("text", "");
        Double reqRate = call.getDouble("rate", 1.0);
        float speakRate = reqRate != null ? Math.max(0.7f, Math.min(2.0f, reqRate.floatValue())) : 1.0f;
        if (text == null || text.trim().isEmpty()) {
            call.resolve();
            return;
        }
        Runnable speakNow = () -> {
            if (previewTts == null) return;
            try {
                Locale loc = (lang != null && lang.toLowerCase(Locale.ROOT).startsWith("ja"))
                        ? Locale.JAPAN
                        : new Locale("id", "ID");
                previewTts.setLanguage(loc);
                if (voiceName != null && !voiceName.trim().isEmpty()) {
                    Set<Voice> voices = previewTts.getVoices();
                    if (voices != null) {
                        for (Voice v : voices) {
                            if (v != null && voiceName.equals(v.getName())) {
                                previewTts.setVoice(v);
                                break;
                            }
                        }
                    }
                }
                previewTts.setSpeechRate(speakRate);
                previewTts.speak(text, TextToSpeech.QUEUE_FLUSH, null, "kd_preview_" + System.currentTimeMillis());
            } catch (Exception ignored) {
            }
        };

        if (previewTts != null && previewTtsReady) {
            speakNow.run();
            call.resolve();
        } else {
            previewTts = new TextToSpeech(getContext(), status -> {
                if (status == TextToSpeech.SUCCESS) {
                    previewTtsReady = true;
                    speakNow.run();
                }
            });
            call.resolve();
        }
    }

    @PluginMethod
    public void openTtsSettings(PluginCall call) {
        try {
            Intent i = new Intent("com.android.settings.TTS_SETTINGS");
            i.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            getContext().startActivity(i);
            call.resolve();
        } catch (Exception e) {
            call.reject("Tidak dapat membuka pengaturan TTS Android.");
        }
    }

    private void sendSimpleAction(String action) {
        Context ctx = getContext();
        Intent i = new Intent(ctx, CommuteAudioService.class);
        i.setAction(action);
        ctx.startService(i);
    }
}
