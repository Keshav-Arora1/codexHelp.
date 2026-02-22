// SuperTouchpad gesture engine: JNI bridge for low-latency UDP packet sending.

#include <arpa/inet.h>
#include <jni.h>
#include <netinet/in.h>
#include <sys/socket.h>
#include <unistd.h>

#include <array>
#include <atomic>
#include <cstdint>
#include <cstring>

namespace {
struct Packet {
  uint64_t seq;
  uint64_t ts_ms;
  int16_t dx;
  int16_t dy;
  uint8_t pressure;
  uint8_t tool;
  uint32_t flags;
} __attribute__((packed));

int g_sock = -1;
struct sockaddr_in g_dest {};
std::atomic<uint64_t> g_seq{1};
std::atomic<bool> g_udp_enabled{true};
std::atomic<int> g_sample_rate_hz{120};

constexpr size_t kRingSize = 256;
std::array<Packet, kRingSize> g_ring{};
std::atomic<uint32_t> g_write_idx{0};

uint64_t now_ms() {
  struct timespec ts {};
  clock_gettime(CLOCK_REALTIME, &ts);
  return static_cast<uint64_t>(ts.tv_sec) * 1000ULL + ts.tv_nsec / 1000000ULL;
}

void ensure_socket() {
  if (g_sock >= 0) return;
  g_sock = socket(AF_INET, SOCK_DGRAM, 0);
}
}  // namespace

extern "C" JNIEXPORT void JNICALL
Java_com_supertouchpad_NativeBridge_initUdp(JNIEnv* env, jobject /*thiz*/, jstring host,
                                             jint port) {
  ensure_socket();
  const char* host_c = env->GetStringUTFChars(host, nullptr);
  std::memset(&g_dest, 0, sizeof(g_dest));
  g_dest.sin_family = AF_INET;
  g_dest.sin_port = htons(static_cast<uint16_t>(port));
  inet_pton(AF_INET, host_c, &g_dest.sin_addr);
  env->ReleaseStringUTFChars(host, host_c);
}

extern "C" JNIEXPORT void JNICALL
Java_com_supertouchpad_NativeBridge_setUdpEnabled(JNIEnv*, jobject, jboolean enabled) {
  g_udp_enabled.store(enabled == JNI_TRUE, std::memory_order_relaxed);
}

extern "C" JNIEXPORT void JNICALL
Java_com_supertouchpad_NativeBridge_setSampleRate(JNIEnv*, jobject, jint hz) {
  g_sample_rate_hz.store(static_cast<int>(hz), std::memory_order_relaxed);
}

extern "C" JNIEXPORT void JNICALL
Java_com_supertouchpad_NativeBridge_encodeAndSendFrame(JNIEnv*, jobject, jfloat dx, jfloat dy,
                                                        jint active) {
  if (!g_udp_enabled.load(std::memory_order_relaxed) || g_sock < 0) return;

  uint32_t idx = g_write_idx.fetch_add(1, std::memory_order_relaxed) % kRingSize;
  Packet& p = g_ring[idx];
  p.seq = g_seq.fetch_add(1, std::memory_order_relaxed);
  p.ts_ms = now_ms();
  p.dx = static_cast<int16_t>(dx);
  p.dy = static_cast<int16_t>(dy);
  p.pressure = active ? 180 : 0;
  p.tool = 1;
  p.flags = static_cast<uint32_t>(g_sample_rate_hz.load(std::memory_order_relaxed));

  sendto(g_sock, &p, sizeof(Packet), 0, reinterpret_cast<sockaddr*>(&g_dest), sizeof(g_dest));
}
