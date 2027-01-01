// JNI bridge to tinyasr's C API (tinyasr.h): one loaded model, one recording ("take") at a time.
// Text crosses as UTF-8 bytes, because NewStringUTF wants Java's modified UTF-8.
#include <jni.h>
#include "tinyasr.h"
#include "tinylid.h"

// no libc headers in this build
extern size_t strlen(const char *s);
extern void *malloc(size_t n);
extern void free(void *p);
#define F(ret, name) JNIEXPORT ret JNICALL Java_dev_mordechai_kolmus_Native_##name
#define MAX 1600

static void fail(JNIEnv *env, const char *why) {
    jclass c = (*env)->FindClass(env, "java/lang/IllegalStateException");
    if (c) (*env)->ThrowNew(env, c, why);
}

F(jlong, load)(JNIEnv *env, jclass k, jstring asr, jstring vad, jint threads) {
    char err[256]; err[0] = 0;
    const char *a = (*env)->GetStringUTFChars(env, asr, 0);
    if (!a) return 0;
    const char *v = (*env)->GetStringUTFChars(env, vad, 0);
    tinyasr_models *m = v ? tinyasr_load_file(a, v, err, sizeof err) : 0;
    if (v) (*env)->ReleaseStringUTFChars(env, vad, v);
    (*env)->ReleaseStringUTFChars(env, asr, a);
    if (!m) { fail(env, err); return 0; }
    tinyasr_set_threads(m, (uint32_t)threads);
    return (jlong)m;
}

F(void, unload)(JNIEnv *env, jclass k, jlong m) { tinyasr_free((tinyasr_models *)m); }

static jbyteArray bytes(JNIEnv *env, const char *s) {
    if (!s) return 0;
    jsize n = (jsize)strlen(s);
    jbyteArray a = (*env)->NewByteArray(env, n);
    if (a) (*env)->SetByteArrayRegion(env, a, 0, n, (const jbyte *)s);
    return a;
}

// A live session: quick guesses (greedy) while a sentence is open, the accurate search (beam 4) when it ends.
// context: NUL-terminated UTF-8 words to listen for, or null. The engine keeps up to 32 phrases. Weight 2.5: its default
// (1.3) did not move Hebrew words in tests, and from 8 up it repeats them where nobody said them.
F(jlong, open)(JNIEnv *env, jclass k, jlong m, jstring lang, jbyteArray context) {
    char err[256]; err[0] = 0;
    const char *l = (*env)->GetStringUTFChars(env, lang, 0);
    if (!l) return 0;
    tinyasr_session *s = tinyasr_session_new((const tinyasr_models *)m, l, 0, 4, 1, err, sizeof err);
    (*env)->ReleaseStringUTFChars(env, lang, l);
    if (!s) { fail(env, err); return 0; }
    if (context) {
        jbyte *c = (*env)->GetByteArrayElements(env, context, 0);
        if (c) {
            tinyasr_session_set_context(s, (const char *)c, 0, 0, 2.5f);
            (*env)->ReleaseByteArrayElements(env, context, c, JNI_ABORT);
        }
    }
    return (jlong)s;
}

// both return the engine's JSON array of events (tinyasr.h: commit, partial, eou)
F(jbyteArray, push)(JNIEnv *env, jclass k, jlong s, jshortArray pcm, jint n) {
    jshort in[MAX]; float x[MAX];
    if (n < 1 || n > MAX || n > (*env)->GetArrayLength(env, pcm)) { fail(env, "bad audio length"); return 0; }
    (*env)->GetShortArrayRegion(env, pcm, 0, n, in);
    for (int i = 0; i < n; i++) x[i] = (float)in[i] / 32768.0f;
    return bytes(env, tinyasr_session_push((tinyasr_session *)s, x, (size_t)n));
}

F(jbyteArray, finish)(JNIEnv *env, jclass k, jlong s) { return bytes(env, tinyasr_session_finish((tinyasr_session *)s)); }

F(void, close)(JNIEnv *env, jclass k, jlong s) { tinyasr_session_free((tinyasr_session *)s); }

// ---- which language is spoken (tinylid)

F(jlong, detector)(JNIEnv *env, jclass k, jbyteArray model, jbyteArray vad, jint threads) {
    jbyte *m = (*env)->GetByteArrayElements(env, model, 0);
    TinylidModel *l = m ? tinylid_load((const uint8_t *)m, (size_t)(*env)->GetArrayLength(env, model)) : 0;
    if (m) (*env)->ReleaseByteArrayElements(env, model, m, JNI_ABORT);
    jbyte *v = l ? (*env)->GetByteArrayElements(env, vad, 0) : 0;
    int ok = v && tinylid_set_vad(l, (const uint8_t *)v, (size_t)(*env)->GetArrayLength(env, vad)) == 0;
    if (v) (*env)->ReleaseByteArrayElements(env, vad, v, JNI_ABORT);
    if (!ok) { tinylid_free(l); fail(env, "language detection did not load"); return 0; }
    tinylid_set_threads(l, (uint32_t)threads);
    return (jlong)l;
}

F(void, freeDetector)(JNIEnv *env, jclass k, jlong l) { tinylid_free((TinylidModel *)l); }

F(jfloatArray, detect)(JNIEnv *env, jclass k, jlong l, jshortArray pcm, jint n, jstring candidates, jfloat least, jbyteArray lang) {
    if (n < 1 || n > (*env)->GetArrayLength(env, pcm) || (*env)->GetArrayLength(env, lang) < 32) { fail(env, "bad audio length"); return 0; }
    float *x = malloc(sizeof(float) * 2 * (size_t)n);
    jshort *in = x ? (*env)->GetShortArrayElements(env, pcm, 0) : 0;
    if (!in) { free(x); return 0; }
    for (int i = 0; i < n; i++) x[i] = (float)in[i] / 32768.0f;
    (*env)->ReleaseShortArrayElements(env, pcm, in, JNI_ABORT);
    int64_t speech = tinylid_speech((const TinylidModel *)l, x, (size_t)n, x + n);
    jfloat r[2] = {speech > 0 ? (float)speech / 16000.0f : 0.0f, 0.0f};
    char code[32]; code[0] = 0;
    if (r[0] >= least) {
        const char *c = (*env)->GetStringUTFChars(env, candidates, 0);
        if (c) {
            float p = 0;
            if (tinylid_detect((const TinylidModel *)l, x, (size_t)n, c, code, sizeof code, &p) == 1) r[1] = p;
            (*env)->ReleaseStringUTFChars(env, candidates, c);
        }
    }
    free(x);
    (*env)->SetByteArrayRegion(env, lang, 0, (jsize)strlen(code) + 1, (const jbyte *)code);
    jfloatArray a = (*env)->NewFloatArray(env, 2);
    if (a) (*env)->SetFloatArrayRegion(env, a, 0, 2, r);
    return a;
}
