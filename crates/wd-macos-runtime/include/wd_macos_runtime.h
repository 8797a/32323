#ifndef WD_MACOS_RUNTIME_H
#define WD_MACOS_RUNTIME_H
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef struct WDMacosRuntime WDMacosRuntime;
typedef struct WDMacosPolicy WDMacosPolicy;
typedef struct { uint8_t *data; size_t len; } WDMacosBuffer;
/* May run concurrently on Rust workers. Zero only after OS completion. */
typedef int32_t (*WDMacosPlatformCallback)(void *, const uint8_t *, size_t);
typedef int32_t (*WDMacosCredentialCallback)(void *, const uint8_t *, size_t, uint8_t *, size_t, size_t *);
uint32_t wd_macos_protocol_version(void);
WDMacosRuntime *wd_macos_runtime_create(WDMacosPlatformCallback, void *);
WDMacosRuntime *wd_macos_runtime_create_with_broker(WDMacosPlatformCallback, WDMacosCredentialCallback, void *);
int32_t wd_macos_runtime_command(WDMacosRuntime *, const uint8_t *, size_t, WDMacosBuffer *);
int32_t wd_macos_runtime_snapshot(WDMacosRuntime *, WDMacosBuffer *);
/* 0 queued, -2 backpressure, -3 not connected. */
int32_t wd_macos_runtime_send_packet(WDMacosRuntime *, const uint8_t *, size_t);
/* 1 packet, 0 empty, negative error. */
int32_t wd_macos_runtime_receive_packet(WDMacosRuntime *, WDMacosBuffer *);
void wd_macos_buffer_free(WDMacosBuffer);
/* Explicit Stop must complete first for intentional network restoration. */
void wd_macos_runtime_destroy(WDMacosRuntime *);
WDMacosPolicy *wd_macos_policy_new_json(const uint8_t *, size_t);
/* 0 PROXY, 1 DIRECT, 2 REJECT, -1 invalid (reject). */
int32_t wd_macos_policy_route_host(const WDMacosPolicy *, const uint8_t *, size_t);
int32_t wd_macos_policy_route_ip(const WDMacosPolicy *, const uint8_t *, size_t);
int32_t wd_macos_policy_route_flow(const WDMacosPolicy *, const uint8_t *, size_t, const uint8_t *, size_t);
void wd_macos_policy_free(WDMacosPolicy *);
#ifdef __cplusplus
}
#endif
#endif
